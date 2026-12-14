// Local cryptographic exercise only. Never provision these keys as real anchors.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import assert from 'node:assert/strict'
import { canonical } from '../history/model.mjs'

const { receipts } = JSON.parse(readFileSync(new URL('../activity/evidence.json', import.meta.url)))
const dir = mkdtempSync(join(tmpdir(), 'omp-t1-'))
const put = (file, data) => writeFileSync(join(dir, file), data)
const run = (...args) => execFileSync('openssl', args, {cwd:dir, stdio:'pipe'})
const policy = '1.3.6.1.4.1.32473.1'
try {
  put('receipt', canonical(receipts[2]))
  put('other', canonical(receipts[1]))
  put('body', canonical(receipts[2].body))
  put('serial', '01\n')
  put('tsa.cnf', `[tsa]
default_tsa = local
[local]
serial = serial
signer_cert = signer.pem
signer_key = signer.key
signer_digest = sha256
certs = root.pem
default_policy = ${policy}
digests = sha256
accuracy = secs:1
ordering = no
tsa_name = yes
ess_cert_id_chain = no
ess_cert_id_alg = sha256
[extensions]
basicConstraints = critical,CA:FALSE
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,timeStamping
`)
  const key = ['-newkey','rsa:2048','-nodes','-sha256']
  run('req','-new','-x509',...key,'-days','1','-subj','/CN=OMP test root',
    '-addext','basicConstraints=critical,CA:TRUE','-keyout','root.key','-out','root.pem')
  run('req','-new',...key,'-subj','/CN=OMP test TSA','-keyout','signer.key','-out','signer.csr')
  run('x509','-req','-in','signer.csr','-CA','root.pem','-CAkey','root.key',
    '-set_serial','2','-days','1','-extfile','tsa.cnf','-extensions','extensions','-out','signer.pem')
  // OpenSSL's CLI chooses the nonce size. This exercises transport, not T1 issuance policy.
  const query = name => run('ts','-query','-data','receipt','-sha256','-cert','-tspolicy',policy,'-out',name)
  query('request')
  run('ts','-reply','-config','tsa.cnf','-queryfile','request','-out','response')
  run('ts','-verify','-queryfile','request','-in','response','-CAfile','root.pem')
  const der = run('ts','-reply','-in','response','-token_out')
  const entry = {seq:3,token:der.toString('base64url')}
  put('token',Buffer.from(entry.token,'base64url'))
  const verify = (...args) => run('ts','-verify','-token_in','-in','token','-CAfile','root.pem',...args)
  verify('-data','receipt')
  query('new-request')
  const fails = fn => assert.throws(fn, e => e.status > 0 && /error|failure/i.test(e.stderr))
  fails(() => verify('-queryfile','new-request'))
  fails(() => verify('-data','body'))
  fails(() => verify('-data','other'))
  der[der.length-1] ^= 1
  put('token',der)
  fails(() => verify('-data','receipt'))
  console.log('Local RFC 3161 round trip passed. Wrong nonce, body, receipt and changed signature rejected.')
} finally {
  rmSync(dir,{recursive:true,force:true})
}
