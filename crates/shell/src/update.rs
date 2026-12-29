//! Offline build: auto-updating, remote downloads, and `gh` CLI calls are disabled.
use crate::jobs::{Link, Msg};
use smooth_core::release::Release;
use std::path::{Path, PathBuf};

/// What came of looking for a new version.
#[allow(dead_code)]
pub enum Answer {
    Newest(Release),
    /// There is no release, or none this program could use.
    Nothing,
    Silence,
}

/// What is remembered between two runs.
#[allow(dead_code)]
pub fn memory_file() -> PathBuf {
    crate::app::file("update.json")
}

#[allow(dead_code)]
pub fn clean() {}

pub fn clean_beside(_exe: &Path) {}

#[allow(dead_code)]
pub fn look(_link: &Link) {}

#[allow(dead_code)]
pub fn fetch(link: &Link, _r: Release, _trial: bool) {
    link.send(Msg::Updated(Err("Offline build: updates disabled".into())));
}

#[allow(dead_code)]
pub fn hand_over(_pid: u32, _version: &str, _args: &[String]) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_update_stubs_are_safe() {
        clean_beside(Path::new(r"C:\NonExistent\smooth.exe"));
        assert!(memory_file().ends_with("update.json"));
    }
}
