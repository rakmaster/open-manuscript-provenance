use anyhow::{Context, Result, ensure};
use clap::Parser;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// OMP 0.1 JSON package
    package: PathBuf,
    /// Exact exported file (hashed as a stream)
    export: PathBuf,
    /// Independently provisioned issuer and public keys
    #[arg(long)]
    pins: PathBuf,
    /// Check this canonical H1 history against the penultimate opening
    #[arg(long)]
    history: Option<PathBuf>,
    /// Check S1 sessions and report client-reported editing minutes
    #[arg(long, requires = "history")]
    activity: Option<PathBuf>,
}
fn metadata(path: &Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 32 * 1024 * 1024;
    let mut bytes = Vec::new();
    File::open(path)
        .with_context(|| path.display().to_string())?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= LIMIT, "metadata exceeds 32 MiB");
    Ok(bytes)
}
fn main() -> Result<()> {
    let args = Args::parse();
    let report = omp_verify::verify_with_activity(
        &metadata(&args.package)?,
        File::open(&args.export).context("opening export")?,
        &metadata(&args.pins)?,
        args.history
            .as_deref()
            .map(metadata)
            .transpose()?
            .as_deref(),
        args.activity
            .as_deref()
            .map(metadata)
            .transpose()?
            .as_deref(),
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
