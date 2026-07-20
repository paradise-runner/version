use crate::detector::{Detector, ProjectInfo, VersionSource};
use std::path::{Path, PathBuf};

pub struct DotnetDetector;

impl Detector for DotnetDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        let csproj_path = find_csproj(root)?;
        let contents = std::fs::read_to_string(&csproj_path).ok()?;

        let mut version = extract_tag(&contents, "Version").or_else(|| extract_tag(&contents, "VersionPrefix"));

        if version.is_none() {
            if let Ok(props) = std::fs::read_to_string(root.join("Directory.Build.props")) {
                version = extract_tag(&props, "Version").or_else(|| extract_tag(&props, "VersionPrefix"));
            }
        }

        let name = csproj_path.file_stem().map(|s| s.to_string_lossy().to_string())?;

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "dotnet",
            manifest_path: csproj_path,
            version_source: VersionSource::Manifest,
        })
    }
}

fn find_csproj(root: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("csproj"))
}

fn extract_tag(contents: &str, tag: &str) -> Option<String> {
    let pattern = format!(r#"<{tag}>([^<]+)</{tag}>"#);
    let re = regex::Regex::new(&pattern).ok()?;
    re.captures(contents).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dotnet").join(name)
    }

    #[test]
    fn detects_version_from_csproj() {
        let info = DotnetDetector.try_detect(&fixture("csproj_version")).unwrap();
        assert_eq!(info.name, "MyService");
        assert_eq!(info.version.as_deref(), Some("5.6.0"));
        assert_eq!(info.ecosystem, "dotnet");
    }

    #[test]
    fn falls_back_to_directory_build_props() {
        let info = DotnetDetector.try_detect(&fixture("directory_build_props")).unwrap();
        assert_eq!(info.name, "MyService");
        assert_eq!(info.version.as_deref(), Some("5.6.0"));
    }

    #[test]
    fn returns_none_when_no_csproj() {
        let dir = tempfile::tempdir().unwrap();
        assert!(DotnetDetector.try_detect(dir.path()).is_none());
    }
}
