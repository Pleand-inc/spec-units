use std::path::Path;
use std::process::{Command, Stdio};

fn output_of(root: &Path, arguments: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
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

#[must_use]
pub fn file_at(root: &Path, commit: &str, path: &str) -> Option<String> {
    output_of(root, &["show", &format!("{commit}:./{path}")])
}
