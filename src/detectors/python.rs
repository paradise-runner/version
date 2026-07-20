use crate::detector::{Detector, ProjectInfo, VersionSource};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Default)]
struct PyProjectToml {
    project: Option<ProjectTable>,
    tool: Option<ToolTable>,
}

#[derive(Deserialize)]
struct ProjectTable {
    name: Option<String>,
    version: Option<String>,
}

#[derive(Deserialize)]
struct ToolTable {
    poetry: Option<PoetryTable>,
}

#[derive(Deserialize)]
struct PoetryTable {
    name: Option<String>,
    version: Option<String>,
}

pub struct PythonDetector;

impl Detector for PythonDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        self.from_pyproject(root)
            .or_else(|| self.from_setup_cfg(root))
            .or_else(|| self.from_setup_py(root))
    }
}

impl PythonDetector {
    fn from_pyproject(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("pyproject.toml");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let parsed: PyProjectToml = match toml::from_str(&contents) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("warning: failed to parse {}: {e}", path.display());
                return None;
            }
        };

        if let Some(project) = parsed.project {
            if let Some(name) = project.name {
                return Some(ProjectInfo {
                    name,
                    version: project.version,
                    ecosystem: "python",
                    manifest_path: path,
                    version_source: VersionSource::Manifest,
                });
            }
        }

        if let Some(poetry) = parsed.tool.and_then(|t| t.poetry) {
            if let Some(name) = poetry.name {
                return Some(ProjectInfo {
                    name,
                    version: poetry.version,
                    ecosystem: "python",
                    manifest_path: path,
                    version_source: VersionSource::Manifest,
                });
            }
        }

        None
    }

    fn from_setup_cfg(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("setup.cfg");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let mut in_metadata = false;
        let mut name = None;
        let mut version = None;

        for line in contents.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                in_metadata = trimmed == "[metadata]";
                continue;
            }
            if !in_metadata {
                continue;
            }
            if let Some((key, value)) = trimmed.split_once('=') {
                match key.trim() {
                    "name" => name = Some(value.trim().to_string()),
                    "version" => version = Some(value.trim().to_string()),
                    _ => {}
                }
            }
        }

        let name = name?;

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "python",
            manifest_path: path,
            version_source: VersionSource::Manifest,
        })
    }

    fn from_setup_py(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("setup.py");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let name = extract_kwarg(&contents, "name")?;
        let version = extract_kwarg(&contents, "version");

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "python",
            manifest_path: path,
            version_source: VersionSource::Manifest,
        })
    }
}

fn extract_kwarg(contents: &str, key: &str) -> Option<String> {
    let pattern = format!(r#"{key}\s*=\s*["']([^"']+)["']"#);
    let re = regex::Regex::new(&pattern).ok()?;
    re.captures(contents).and_then(|c| c.get(1)).map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/python").join(name)
    }

    #[test]
    fn detects_pep621_project_table() {
        let info = PythonDetector.try_detect(&fixture("pep621")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("2.1.0"));
        assert_eq!(info.ecosystem, "python");
    }

    #[test]
    fn detects_poetry_table() {
        let info = PythonDetector.try_detect(&fixture("poetry")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("2.1.0"));
    }

    #[test]
    fn returns_none_version_when_dynamic() {
        let info = PythonDetector.try_detect(&fixture("dynamic_version")).unwrap();
        assert_eq!(info.version, None);
    }

    #[test]
    fn falls_back_to_setup_cfg() {
        let info = PythonDetector.try_detect(&fixture("setup_cfg_only")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("2.1.0"));
    }

    #[test]
    fn falls_back_to_setup_py() {
        let info = PythonDetector.try_detect(&fixture("setup_py_only")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("2.1.0"));
    }

    #[test]
    fn returns_none_when_nothing_present() {
        let dir = tempfile::tempdir().unwrap();
        assert!(PythonDetector.try_detect(dir.path()).is_none());
    }
}
