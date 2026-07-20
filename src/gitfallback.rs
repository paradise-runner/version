use std::path::Path;
use std::process::Command;

pub fn git_tag_version(root: &Path) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("describe")
        .arg("--tags")
        .arg("--abbrev=0")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let tag = String::from_utf8(output.stdout).ok()?;
    let tag = tag.trim();
    if tag.is_empty() {
        return None;
    }

    Some(tag.strip_prefix('v').unwrap_or(tag).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use tempfile::tempdir;

    fn init_repo(dir: &std::path::Path) {
        Command::new("git").arg("init").arg("-q").current_dir(dir).status().unwrap();
        Command::new("git")
            .args(["-c", "user.email=test@test.com", "-c", "user.name=test", "commit", "--allow-empty", "-q", "-m", "init"])
            .current_dir(dir)
            .status()
            .unwrap();
    }

    #[test]
    fn returns_none_when_no_tags() {
        let dir = tempdir().unwrap();
        init_repo(dir.path());
        assert_eq!(git_tag_version(dir.path()), None);
    }

    #[test]
    fn returns_stripped_version_from_latest_tag() {
        let dir = tempdir().unwrap();
        init_repo(dir.path());
        Command::new("git")
            .args(["tag", "v1.2.3"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert_eq!(git_tag_version(dir.path()), Some("1.2.3".to_string()));
    }
}
