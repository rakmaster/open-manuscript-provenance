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
    /// Canonical L1 index. Emits a private L1 and P1 report.
    #[arg(long, requires = "policy")]
    longitudinal: Option<PathBuf>,
    /// Earlier canonical H1, specified as SEQ=PATH (repeatable)
    #[arg(long, requires = "longitudinal")]
    snapshot_history: Vec<String>,
    /// Optional earlier export, specified as SEQ=PATH (repeatable)
    #[arg(long, requires = "longitudinal")]
    snapshot_file: Vec<String>,
    /// Identify all disclosed files as plain UTF-8 manuscript text
    #[arg(long, requires = "longitudinal")]
    plain_text: bool,
    #[arg(long, requires = "longitudinal")]
    minimum_points: Option<usize>,
    #[arg(long, requires = "longitudinal")]
    minimum_seconds: Option<u64>,
    #[arg(long, requires = "longitudinal")]
    delay_tolerance_seconds: Option<u64>,
    #[arg(long, requires = "longitudinal")]
    require_files: bool,
    /// Render a P1 or combined L1 report under the supplied trust policy
    #[arg(long, value_enum, requires = "policy")]
    report: Option<Format>,
    /// Publisher-controlled editorial requirements for a P1 report
    #[arg(long, requires = "policy")]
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

    let history = args.history.as_deref().map(metadata).transpose()?;
    let activity = args.activity.as_deref().map(metadata).transpose()?;
    let report = if let Some(path) = args.policy {
        let policy = omp_verify::trust::Policy::parse(&metadata(&path)?)?;
        if args.longitudinal.is_some() || args.report.is_some() || args.criteria.is_some() {
            let criteria = args
                .criteria
                .as_deref()
                .map(|path| omp_verify::publisher::Criteria::parse(&metadata(path)?))
                .transpose()?;
            let mandatory = criteria
                .as_ref()
                .and_then(omp_verify::publisher::Criteria::longitudinal);
            if args.longitudinal.is_some() || mandatory.is_some() {
                use omp_verify::longitudinal::{self, Requirements, Submission};
                ensure!(
                    !args.plain_text || mandatory.is_none_or(|rule| rule.plain_text),
                    "saved criteria disable plain text comparison"
                );
                let index = args.longitudinal.as_deref().map(metadata).transpose()?;
                let n = serde_json::from_slice::<serde_json::Value>(&package)?["receipts"]
                    .as_array()
                    .context("missing receipts")?
                    .len() as u64;
                let mut budget = 128 * 1024 * 1024usize;
                let mut load =
                    |args: Vec<String>| -> Result<std::collections::BTreeMap<u64, Vec<u8>>> {
                        let mut map = std::collections::BTreeMap::new();
                        for arg in args {
                            let (seq, path) = arg.split_once('=').context("expected SEQ=PATH")?;
                            let q = seq.parse::<u64>()?;
                            ensure!(
                                q < n && !map.contains_key(&q),
                                "duplicate or non-earlier sequence"
                            );
                            let bytes = metadata(Path::new(path))?;
                            budget = budget
                                .checked_sub(bytes.len())
                                .context("earlier artifacts exceed 128 MiB")?;
                            map.insert(q, bytes);
                        }
                        Ok(map)
                    };
                let mut histories = load(args.snapshot_history)?;
                let mut files = load(args.snapshot_file)?;
                if let Some(h) = history {
                    histories.insert(n, h);
                }
                files.insert(n, metadata(&args.export)?);
                let s = Submission {
                    index: index.as_deref(),
                    histories: histories.iter().map(|(&q, b)| (q, b.as_slice())).collect(),
                    files: files.iter().map(|(&q, b)| (q, b.as_slice())).collect(),
                    activity: activity.as_deref(),
                };
                let requirements = Requirements {
                    minimum_points: args.minimum_points.unwrap_or(2),
                    minimum_seconds: args.minimum_seconds.unwrap_or(0),
                    plain_text: args.plain_text,
                    require_files: args.require_files,
                    delay_tolerance_seconds: args.delay_tolerance_seconds,
                };
                let result = longitudinal::report(
                    &package,
                    s,
                    &policy,
                    jiff::Timestamp::now(),
                    criteria.as_ref(),
                    requirements,
                )?;
                match args.report.unwrap_or(Format::Json) {
                    Format::Json => println!("{}", serde_json::to_string_pretty(&result)?),
                    Format::Html => println!("{}", result.html()?),
                }
                ensure!(
                    result.intake_eligible,
                    "combined intake blocked, see report"
                );
                return Ok(());
            }
            let format = args
                .report
                .context("criteria require --report or --longitudinal")?;
            let mut export = match File::open(&args.export) {
                Ok(f) => Some(f),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => return Err(e.into()),
            };
            let report = omp_verify::publisher::report(
                &package,
                export.as_mut().map(|f| f as &mut dyn Read),
                &policy,
                jiff::Timestamp::now(),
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
                "P1 production intake is not eligible, see report blockers"
            );
            return Ok(());
        }
        omp_verify::verify_with_policy(
            &package,
            File::open(&args.export).context("opening export")?,
            &policy,
            jiff::Timestamp::now(),
            history.as_deref(),
            activity.as_deref(),
        )?
    } else {
        omp_verify::verify_with_activity(
            &package,
            File::open(&args.export).context("opening export")?,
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
