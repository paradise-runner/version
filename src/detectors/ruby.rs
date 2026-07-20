use crate::detector::{Detector, ProjectInfo, VersionSource};
use std::path::{Path, PathBuf};

pub struct RubyDetector;

impl Detector for RubyDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let gemspec_path = find_gemspec(root)?;
        let contents = std::fs::read_to_string(&gemspec_path).ok()?;

        let name_re = regex::Regex::new(r#"\.name\s*=\s*["']([^"']+)["']"#).unwrap();
        let version_re = regex::Regex::new(r#"\.version\s*=\s*["']([^"']+)["']"#).unwrap();

        let name = name_re.captures(&contents).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());

        let name = match name {
            Some(n) => n,
            None => {
                eprintln!("warning: no `.name =` found in {}", gemspec_path.display());
                return None;
            }
        };

        let version = version_re
            .captures(&contents)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .or_else(|| find_version_rb(root));

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "ruby",
            manifest_path: gemspec_path,
            version_source: VersionSource::Manifest,
        })
    }
}

fn find_gemspec(root: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("gemspec"))
}

fn find_version_rb(root: &Path) -> Option<String> {
    let version_re = regex::Regex::new(r#"VERSION\s*=\s*["']([^"']+)["']"#).unwrap();
    walk_for_version(&root.join("lib"), &version_re)
}

fn walk_for_version(dir: &Path, re: &regex::Regex) -> Option<String> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            if let Some(v) = walk_for_version(&path, re) {
                return Some(v);
            }
        } else if path.file_name().and_then(|n| n.to_str()) == Some("version.rb") {
            if let Ok(contents) = std::fs::read_to_string(&path) {
                if let Some(c) = re.captures(&contents) {
                    return c.get(1).map(|m| m.as_str().to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ruby").join(name)
    }

    #[test]
    fn detects_inline_version() {
        let info = RubyDetector.try_detect(&fixture("inline_version")).unwrap();
        assert_eq!(info.name, "my_gem");
        assert_eq!(info.version.as_deref(), Some("1.0.4"));
        assert_eq!(info.ecosystem, "ruby");
    }

    #[test]
    fn falls_back_to_version_rb_constant() {
        let info = RubyDetector.try_detect(&fixture("version_rb")).unwrap();
        assert_eq!(info.name, "my_gem");
        assert_eq!(info.version.as_deref(), Some("1.0.4"));
    }

    #[test]
    fn returns_none_when_no_gemspec() {
        let dir = tempfile::tempdir().unwrap();
        assert!(RubyDetector.try_detect(dir.path()).is_none());
    }
}
