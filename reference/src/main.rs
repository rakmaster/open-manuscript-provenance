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
    #[arg(long, required_unless_present = "policy", conflicts_with = "policy")]
    pins: Option<PathBuf>,
    /// Publisher-controlled offline T1 trust policy
    #[arg(long)]
    policy: Option<PathBuf>,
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
    let package = metadata(&args.package)?;
    let file = File::open(&args.export).context("opening export")?;
    let history = args.history.as_deref().map(metadata).transpose()?;
    let activity = args.activity.as_deref().map(metadata).transpose()?;
    let report = if let Some(path) = args.policy {
        let policy = omp_verify::trust::Policy::parse(&metadata(&path)?)?;
        omp_verify::verify_with_policy(
            &package,
            file,
            &policy,
            std::time::SystemTime::now().into(),
            history.as_deref(),
            activity.as_deref(),
        )?
    } else {
        omp_verify::verify_with_activity(
            &package,
            file,
            &metadata(&args.pins.context("missing pins")?)?,
            history.as_deref(),
            activity.as_deref(),
        )?
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    ensure!(
        report.trust.as_ref().is_none_or(|r| r.trusted_chain
            && r.required_bounds_met
            && r.receipts
                .iter()
                .all(|d| matches!(d.timestamp.status, "missing" | "bounded"))),
        "trust requirements or supplied evidence failed, see JSON"
    );
    Ok(())
}
