use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

mod detector;
mod detectors;
mod gitfallback;

use detector::{Detector, ProjectInfo, VersionSource};
use detectors::node::NodeDetector;
use detectors::rust::RustDetector;
use detectors::go::GoDetector;
use detectors::python::PythonDetector;
use detectors::elixir::ElixirDetector;
use detectors::jvm::JvmDetector;
use detectors::ruby::RubyDetector;
use detectors::php::PhpDetector;
use detectors::dotnet::DotnetDetector;
use detectors::swift::SwiftDetector;

#[derive(Parser)]
#[command(name = "version", version, about = "Find the name and version of the project in a repo")]
struct Cli {
    /// Path to the repo root to inspect
    path: PathBuf,

    /// Output as JSON instead of plain text
    #[arg(long)]
    json: bool,

    /// Only print the version string (useful for scripting)
    #[arg(long)]
    only_version: bool,

    /// Only print the project name (useful for scripting)
    #[arg(long)]
    only_name: bool,
}

fn registry() -> Vec<Box<dyn Detector>> {
    vec![
        Box::new(NodeDetector),
        Box::new(RustDetector),
        Box::new(GoDetector),
        Box::new(PythonDetector),
        Box::new(ElixirDetector),
        Box::new(JvmDetector),
        Box::new(RubyDetector),
        Box::new(PhpDetector),
        Box::new(DotnetDetector),
        Box::new(SwiftDetector),
    ]
}

fn run(root: &std::path::Path) -> Result<Vec<ProjectInfo>, String> {
    if !root.is_dir() {
        return Err(format!("not a directory: {}", root.display()));
    }

    let mut results: Vec<ProjectInfo> = registry()
        .iter()
        .filter_map(|d| d.try_detect(root))
        .collect();

    if results.is_empty() {
        return Err(format!(
            "no recognized project manifest found in {}",
            root.display()
        ));
    }

    for result in &mut results {
        if result.version.is_none() {
            match gitfallback::git_tag_version(root) {
                Some(v) => {
                    result.version = Some(v);
                    result.version_source = VersionSource::GitTag;
                }
                None => {
                    result.version_source = VersionSource::Unknown;
                }
            }
        }
    }

    Ok(results)
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match run(&cli.path) {
        Ok(results) => {
            if cli.json {
                if cli.only_version || cli.only_name {
                    let filtered: Vec<serde_json::Value> = results
                        .iter()
                        .map(|r| {
                            let mut obj = serde_json::Map::new();
                            if cli.only_name {
                                obj.insert(
                                    "name".to_string(),
                                    serde_json::Value::String(r.name.clone()),
                                );
                            }
                            if cli.only_version {
                                let v = r
                                    .version
                                    .clone()
                                    .unwrap_or_else(|| "(unknown)".to_string());
                                obj.insert("version".to_string(), serde_json::Value::String(v));
                            }
                            serde_json::Value::Object(obj)
                        })
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&filtered).unwrap());
                } else {
                    println!("{}", serde_json::to_string_pretty(&results).unwrap());
                }
            } else if cli.only_version && cli.only_name {
                for r in &results {
                    let version = r.version.clone().unwrap_or_else(|| "(unknown)".to_string());
                    println!("{} {}", r.name, version);
                }
            } else if cli.only_version {
                for r in &results {
                    let version = r.version.clone().unwrap_or_else(|| "(unknown)".to_string());
                    println!("{version}");
                }
            } else if cli.only_name {
                for r in &results {
                    println!("{}", r.name);
                }
            } else {
                for r in &results {
                    let version = r.version.clone().unwrap_or_else(|| "(unknown)".to_string());
                    let filename = r
                        .manifest_path
                        .file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default();
                    println!("{} {} ({}, {})", r.name, version, r.ecosystem, filename);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn errors_when_no_manifest_found() {
        let dir = tempdir().unwrap();
        let result = run(dir.path());
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("no recognized project manifest found"));
    }

    #[test]
    fn errors_when_path_is_not_a_directory() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("not_a_dir");
        std::fs::write(&file_path, "").unwrap();
        let result = run(&file_path);
        assert!(result.is_err());
    }
}
