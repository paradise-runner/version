use crate::detector::{Detector, ProjectInfo, VersionSource};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct ComposerJson {
    name: Option<String>,
    version: Option<String>,
}

pub struct PhpDetector;

impl Detector for PhpDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("composer.json");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let manifest: ComposerJson = match serde_json::from_str(&contents) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("warning: failed to parse {}: {e}", path.display());
                return None;
            }
        };

        let name = manifest.name?;

        Some(ProjectInfo {
            name,
            version: manifest.version,
            ecosystem: "php",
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/php").join(name)
    }

    #[test]
    fn detects_name_and_version() {
        let info = PhpDetector.try_detect(&fixture("with_version")).unwrap();
        assert_eq!(info.name, "acme/my-service");
        assert_eq!(info.version.as_deref(), Some("4.0.0"));
        assert_eq!(info.ecosystem, "php");
    }

    #[test]
    fn returns_none_version_when_absent() {
        let info = PhpDetector.try_detect(&fixture("without_version")).unwrap();
        assert_eq!(info.version, None);
    }

    #[test]
    fn returns_none_when_no_composer_json() {
        let dir = tempfile::tempdir().unwrap();
        assert!(PhpDetector.try_detect(dir.path()).is_none());
    }
}
