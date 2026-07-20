use crate::detector::{Detector, ProjectInfo, VersionSource};
use std::path::Path;

pub struct SwiftDetector;

impl Detector for SwiftDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("Package.swift");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let name_re = regex::Regex::new(r#"name:\s*"([^"]+)""#).unwrap();

        let name = name_re.captures(&contents).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());

        let name = match name {
            Some(n) => n,
            None => {
                eprintln!("warning: no `name:` found in {}", path.display());
                return None;
            }
        };

        Some(ProjectInfo {
            name,
            version: None,
            ecosystem: "swift",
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/swift").join(name)
    }

    #[test]
    fn detects_name_no_version() {
        let info = SwiftDetector.try_detect(&fixture("valid")).unwrap();
        assert_eq!(info.name, "MyService");
        assert_eq!(info.version, None);
        assert_eq!(info.ecosystem, "swift");
    }

    #[test]
    fn returns_none_without_name() {
        assert!(SwiftDetector.try_detect(&fixture("no_name")).is_none());
    }

    #[test]
    fn returns_none_when_no_package_swift() {
        let dir = tempfile::tempdir().unwrap();
        assert!(SwiftDetector.try_detect(dir.path()).is_none());
    }
}
