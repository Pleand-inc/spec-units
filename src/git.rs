use std::path::Path;
use std::process::{Command, Stdio};

use crate::check::base_of;

fn bytes_of(root: &Path, arguments: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

fn output_of(root: &Path, arguments: &[&str]) -> Option<String> {
    String::from_utf8(bytes_of(root, arguments)?).ok()
}

#[must_use]
pub fn branch(root: &Path) -> Option<String> {
    let name = output_of(root, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    let name = name.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

#[must_use]
pub fn head(root: &Path) -> Option<String> {
    let commit = output_of(root, &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])?;
    let commit = commit.trim();
    if commit.is_empty() {
        None
    } else {
        Some(commit.to_string())
    }
}

#[must_use]
pub fn holds_commit(root: &Path, commit: &str) -> bool {
    output_of(root, &["cat-file", "-e", &format!("{commit}^{{commit}}")]).is_some()
}

fn hash_of(root: &Path, revision: &str) -> Option<String> {
    let answer = output_of(root, &["rev-parse", "--verify", "--quiet", revision])?;
    base_of(&answer)
}

#[must_use]
pub fn commit_of(root: &Path, revision: &str) -> Option<String> {
    let named = hash_of(root, revision)?;
    hash_of(root, &format!("{named}^{{commit}}"))
}

#[must_use]
pub fn is_reachable_from_head(root: &Path, commit: &str) -> bool {
    output_of(root, &["merge-base", "--is-ancestor", commit, "HEAD"]).is_some()
}

#[must_use]
pub fn holds_folder(root: &Path, commit: &str, path: &str) -> bool {
    output_of(root, &["cat-file", "-t", &format!("{commit}:./{path}")])
        .is_some_and(|kind| kind.trim() == "tree")
}

#[must_use]
pub fn files_at(root: &Path, commit: &str, folder: &str) -> Vec<String> {
    let folder = format!("{folder}/");
    let listed = bytes_of(
        root,
        &["ls-tree", "-r", "-z", "--name-only", commit, "--", &folder],
    )
    .unwrap_or_default();
    listed
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect()
}

#[must_use]
pub fn file_at(root: &Path, commit: &str, path: &str) -> Option<String> {
    output_of(root, &["show", &format!("{commit}:./{path}")])
}
