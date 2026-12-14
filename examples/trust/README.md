# T1 exercises

Run from the repository root with Node.js 22+ and an OpenSSL CLI supporting the ts command (tested with OpenSSL 4.0.3).

- `node examples/activity/check.mjs` verifies the three S1 test receipts.
- `node examples/trust/token.mjs` timestamps the third receipt using a temporary local root and signer. It checks the response against the request and verifies the extracted DER token against the receipt. All generated keys and tokens stay in a temporary directory removed on exit. No network access or system trust-store changes are needed.
- `node examples/trust/check.mjs` exercises policy decisions using synthetic inputs. A time of 2 seconds with half a second uncertainty does not clear a compromise cutoff at 2.5 seconds. It clears one a microsecond later.

These are separate exercises. The TSA and witness are simulated in the same environment, so **no independent time is established**. The CLI generates its own nonce and the certificate may be newly issued within the accuracy window. The transport exercise does not enforce T1 nonce length, full historical validity, revocation, policy distribution or operator independence. The policy examples assume prevalidated inputs and do not parse certificates. Neither exercise is a production verifier.
