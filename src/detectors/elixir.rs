use crate::detector::{Detector, ProjectInfo, VersionSource};
use std::path::Path;

pub struct ElixirDetector;

impl Detector for ElixirDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("mix.exs");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;

        let app_re = regex::Regex::new(r"app:\s*:([A-Za-z0-9_]+)").unwrap();
        let version_re = regex::Regex::new(r#"version:\s*"([^"]+)""#).unwrap();

        let name = app_re.captures(&contents).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());

        let name = match name {
            Some(n) => n,
            None => {
                eprintln!("warning: no `app:` key found in {}", path.display());
                return None;
            }
        };

        let version = version_re.captures(&contents).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "elixir",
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/elixir").join(name)
    }

    #[test]
    fn detects_app_and_version() {
        let info = ElixirDetector.try_detect(&fixture("valid")).unwrap();
        assert_eq!(info.name, "my_service");
        assert_eq!(info.version.as_deref(), Some("0.5.1"));
        assert_eq!(info.ecosystem, "elixir");
    }

    #[test]
    fn returns_none_without_app_key() {
        assert!(ElixirDetector.try_detect(&fixture("no_app")).is_none());
    }

    #[test]
    fn returns_none_when_no_mix_exs() {
        let dir = tempfile::tempdir().unwrap();
        assert!(ElixirDetector.try_detect(dir.path()).is_none());
    }
}
