use crate::detector::{Detector, ProjectInfo, VersionSource};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct PackageJson {
    name: Option<String>,
    version: Option<String>,
}

pub struct NodeDetector;

impl Detector for NodeDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("package.json");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let pkg: PackageJson = match serde_json::from_str(&contents) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("warning: failed to parse {}: {e}", path.display());
                return None;
            }
        };

        let name = pkg.name?;

        Some(ProjectInfo {
            name,
            version: pkg.version,
            ecosystem: "node",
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/node").join(name)
    }

    #[test]
    fn detects_name_and_version() {
        let info = NodeDetector.try_detect(&fixture("valid")).unwrap();
        assert_eq!(info.name, "my-app");
        assert_eq!(info.version.as_deref(), Some("1.4.2"));
        assert_eq!(info.ecosystem, "node");
    }

    #[test]
    fn returns_none_version_when_missing() {
        let info = NodeDetector.try_detect(&fixture("missing_version")).unwrap();
        assert_eq!(info.version, None);
    }

    #[test]
    fn returns_none_on_malformed_json() {
        assert!(NodeDetector.try_detect(&fixture("malformed")).is_none());
    }

    #[test]
    fn returns_none_when_no_package_json() {
        let dir = tempfile::tempdir().unwrap();
        assert!(NodeDetector.try_detect(dir.path()).is_none());
    }
}
