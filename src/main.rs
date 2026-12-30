use clap::Parser;
use rust_rollout_analyzer::{AnalysisResult, analyze};
use std::{fs::File, path::PathBuf};

#[derive(Parser)]
#[command(about = "Summarize one or more robot rollout CSV files")]
struct Args {
    #[arg(required = true)]
    files: Vec<PathBuf>,
}

fn main() -> AnalysisResult<()> {
    let reports = Args::parse()
        .files
        .into_iter()
        .map(|path| {
            let file = File::open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            let report = analyze(file).map_err(|error| format!("{}: {error}", path.display()))?;
            Ok(serde_json::json!({"file": path, "report": report}))
        })
        .collect::<AnalysisResult<Vec<_>>>()?;
    println!("{}", serde_json::to_string_pretty(&reports)?);
    Ok(())
}
