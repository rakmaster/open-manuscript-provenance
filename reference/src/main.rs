use anyhow::{Context, Result, ensure};
use clap::Parser;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, clap::ValueEnum)]
enum Format {
    Json,
    Html,
}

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
    /// Render a P1 report under the supplied trust policy
    #[arg(long, value_enum, requires = "policy")]
    report: Option<Format>,
    /// Publisher-controlled editorial requirements for a P1 report
    #[arg(long, requires = "report")]
    criteria: Option<PathBuf>,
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
    let file = File::open(&args.export);
    let history = args.history.as_deref().map(metadata).transpose()?;
    let activity = args.activity.as_deref().map(metadata).transpose()?;
    let report = if let Some(path) = args.policy {
        let policy = omp_verify::trust::Policy::parse(&metadata(&path)?)?;
        if let Some(format) = args.report {
            let criteria = args
                .criteria
                .as_deref()
                .map(|path| omp_verify::publisher::Criteria::parse(&metadata(path)?))
                .transpose()?;
            let mut export = match file {
                Ok(f) => Some(f),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => return Err(e.into()),
            };
            let report = omp_verify::publisher::report(
                &package,
                export.as_mut().map(|f| f as &mut dyn Read),
                &policy,
                std::time::SystemTime::now().into(),
                criteria.as_ref(),
                history.as_deref(),
                activity.as_deref(),
            )?;
            match format {
                Format::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                Format::Html => println!("{}", report.html()?),
            }
            ensure!(
                report.success(),
                "verification or publisher requirements not satisfied, see report"
            );
            return Ok(());
        }
        omp_verify::verify_with_policy(
            &package,
            file.context("opening export")?,
            &policy,
            std::time::SystemTime::now().into(),
            history.as_deref(),
            activity.as_deref(),
        )?
    } else {
        omp_verify::verify_with_activity(
            &package,
            file.context("opening export")?,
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
