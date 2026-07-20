use crate::detector::{Detector, ProjectInfo, VersionSource};
use std::path::Path;

pub struct GoDetector;

impl Detector for GoDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("go.mod");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let module_path = contents
            .lines()
            .find_map(|line| line.trim().strip_prefix("module "))
            .map(|m| m.trim());

        let module_path = match module_path {
            Some(m) => m,
            None => {
                eprintln!("warning: no `module` directive found in {}", path.display());
                return None;
            }
        };

        let name = module_path.rsplit('/').next().unwrap_or(module_path).to_string();

        Some(ProjectInfo {
            name,
            version: None,
            ecosystem: "go",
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/go").join(name)
    }

    #[test]
    fn detects_name_from_module_path() {
        let info = GoDetector.try_detect(&fixture("valid")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version, None);
        assert_eq!(info.ecosystem, "go");
    }

    #[test]
    fn returns_none_without_module_line() {
        assert!(GoDetector.try_detect(&fixture("no_module_line")).is_none());
    }

    #[test]
    fn returns_none_when_no_go_mod() {
        let dir = tempfile::tempdir().unwrap();
        assert!(GoDetector.try_detect(dir.path()).is_none());
    }
}
