//! Offline RFC 3161 request and validated response import.
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use omp_verify::trust;
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
};

#[derive(Parser)]
struct Args {
    package: PathBuf,
    seq: u64,
    /// New output file. Existing files will not be overwritten.
    output: PathBuf,
    #[command(subcommand)]
    action: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Create a binary DER TimeStampReq for external delivery.
    Request { oid: String },
    /// Validate the reply and write a copy of the package containing the DER token.
    Attach {
        request: PathBuf,
        response: PathBuf,
        policy: PathBuf,
    },
}
fn read(path: PathBuf) -> Result<Vec<u8>> {
    const LIMIT: u64 = 32 * 1024 * 1024;
    let mut raw = vec![];
    File::open(path)?.take(LIMIT + 1).read_to_end(&mut raw)?;
    ensure!(raw.len() as u64 <= LIMIT, "input exceeds 32 MiB");
    Ok(raw)
}

fn main() -> Result<()> {
    let args = Args::parse();
    let package = read(args.package)?;
    let bytes = match args.action {
        Action::Request { oid } => trust::request(&package, args.seq, &oid)?,
        Action::Attach {
            request,
            response,
            policy,
        } => trust::attach(
            &package,
            args.seq,
            &read(request)?,
            &read(response)?,
            &trust::Policy::parse(&read(policy)?)?,
            std::time::SystemTime::now().into(),
        )?,
    };
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(args.output)?
        .write_all(&bytes)?;
    Ok(())
}
