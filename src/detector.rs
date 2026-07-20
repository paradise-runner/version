use std::path::PathBuf;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionSource {
    Manifest,
    GitTag,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectInfo {
    pub name: String,
    pub version: Option<String>,
    pub ecosystem: &'static str,
    pub manifest_path: PathBuf,
    pub version_source: VersionSource,
}

pub trait Detector {
    fn try_detect(&self, root: &std::path::Path) -> Option<ProjectInfo>;
}
