use crate::detector::{Detector, ProjectInfo, VersionSource};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct CargoToml {
    package: Option<CargoPackage>,
}

#[derive(Deserialize)]
struct CargoPackage {
    name: String,
    version: Option<String>,
}

pub struct RustDetector;

impl Detector for RustDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("Cargo.toml");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let manifest: CargoToml = match toml::from_str(&contents) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("warning: failed to parse {}: {e}", path.display());
                return None;
            }
        };

        let package = manifest.package?;

        Some(ProjectInfo {
            name: package.name,
            version: package.version,
            ecosystem: "rust",
            manifest_path: path,
            version_source: VersionSource::Manifest,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rust").join(name)
    }

    #[test]
    fn detects_name_and_version() {
        let info = RustDetector.try_detect(&fixture("valid")).unwrap();
        assert_eq!(info.name, "my-lib");
        assert_eq!(info.version.as_deref(), Some("0.3.0"));
        assert_eq!(info.ecosystem, "rust");
    }

    #[test]
    fn skips_workspace_only_manifest() {
        assert!(RustDetector.try_detect(&fixture("workspace_only")).is_none());
    }

    #[test]
    fn returns_none_on_malformed_toml() {
        assert!(RustDetector.try_detect(&fixture("malformed")).is_none());
    }
}
