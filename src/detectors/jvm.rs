use crate::detector::{Detector, ProjectInfo, VersionSource};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::path::Path;

pub struct JvmDetector;

impl Detector for JvmDetector {
    fn try_detect(&self, root: &Path) -> Option<ProjectInfo> {
        self.from_pom(root)
            .or_else(|| self.from_gradle(root, "build.gradle"))
            .or_else(|| self.from_gradle(root, "build.gradle.kts"))
            .or_else(|| self.from_gradle_properties(root))
    }
}

impl JvmDetector {
    fn from_pom(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("pom.xml");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let mut reader = Reader::from_str(&contents);
        reader.trim_text(true);

        let mut depth = 0;
        let mut current_tag = String::new();
        let mut name = None;
        let mut version = None;
        let mut buf = Vec::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => {
                    depth += 1;
                    current_tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                }
                Ok(Event::Text(t)) => {
                    if depth == 2 {
                        let text = t.unescape().unwrap_or_default().to_string();
                        match current_tag.as_str() {
                            "artifactId" if name.is_none() => name = Some(text),
                            "version" if version.is_none() => version = Some(text),
                            _ => {}
                        }
                    }
                }
                Ok(Event::End(_)) => depth -= 1,
                Ok(Event::Eof) => break,
                Err(e) => {
                    eprintln!("warning: failed to parse {}: {e}", path.display());
                    return None;
                }
                _ => {}
            }
            buf.clear();
        }

        let name = name?;

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "jvm",
            manifest_path: path,
            version_source: VersionSource::Manifest,
        })
    }

    fn from_gradle(&self, root: &Path, filename: &str) -> Option<ProjectInfo> {
        let path = root.join(filename);
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;

        let name_re = regex::Regex::new(r#"rootProject\.name\s*=\s*['"]([^'"]+)['"]"#).unwrap();
        let version_re = regex::Regex::new(r#"^version\s*=\s*['"]([^'"]+)['"]"#).unwrap();

        let name = name_re
            .captures(&contents)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .or_else(|| root.file_name().map(|n| n.to_string_lossy().to_string()))?;

        let version = contents
            .lines()
            .find_map(|line| version_re.captures(line.trim()))
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string());

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "jvm",
            manifest_path: path,
            version_source: VersionSource::Manifest,
        })
    }

    fn from_gradle_properties(&self, root: &Path) -> Option<ProjectInfo> {
        let path = root.join("gradle.properties");
        if !path.is_file() {
            return None;
        }

        let contents = std::fs::read_to_string(&path).ok()?;
        let version = contents
            .lines()
            .find_map(|line| line.trim().strip_prefix("version=").map(|v| v.trim().to_string()));

        let name = root.file_name().map(|n| n.to_string_lossy().to_string())?;

        Some(ProjectInfo {
            name,
            version,
            ecosystem: "jvm",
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/jvm").join(name)
    }

    #[test]
    fn detects_from_pom_xml_ignoring_parent_tags() {
        let info = JvmDetector.try_detect(&fixture("maven")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("3.2.1"));
        assert_eq!(info.ecosystem, "jvm");
    }

    #[test]
    fn detects_from_gradle_groovy() {
        let info = JvmDetector.try_detect(&fixture("gradle_groovy")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("3.2.1"));
    }

    #[test]
    fn detects_from_gradle_kotlin() {
        let info = JvmDetector.try_detect(&fixture("gradle_kotlin")).unwrap();
        assert_eq!(info.name, "my-service");
        assert_eq!(info.version.as_deref(), Some("3.2.1"));
    }

    #[test]
    fn falls_back_to_gradle_properties() {
        let info = JvmDetector.try_detect(&fixture("gradle_properties_only")).unwrap();
        assert_eq!(info.version.as_deref(), Some("3.2.1"));
    }

    #[test]
    fn returns_none_when_nothing_present() {
        let dir = tempfile::tempdir().unwrap();
        assert!(JvmDetector.try_detect(dir.path()).is_none());
    }
}
