use std::path::Path;

use crate::apply::{chosen, Disk, RealDisk};
use crate::check::{base_in, open_units, Problem, BASE, OPEN};
use crate::git;

pub struct Rebased {
    pub name: String,
    pub path: String,
    pub before: Option<String>,
    pub base: String,
}

pub fn rebase(root: &Path, name: Option<&str>, revision: &str) -> Result<Rebased, Vec<Problem>> {
    let unit = chosen(open_units(root)?, name, |unit| unit)?;
    let path = format!("{OPEN}/{unit}");
    let base_path = format!("{path}/{BASE}");
    let refusal =
        |kind: &'static str, message: String| Problem::at(kind, &base_path, message).of_unit(&unit);

    let Some(base) = git::commit_of(root, revision) else {
        return Err(vec![refusal(
            "commit-unknown",
            format!("the revision {revision} names no commit in this repository"),
        )]);
    };
    let mut problems = Vec::new();
    if !git::is_reachable_from_head(root, &base) {
        problems.push(refusal(
            "commit-not-on-the-branch",
            format!(
                "the commit {base} is not reachable from HEAD, so name a commit of the base branch that this branch took in"
            ),
        ));
    }
    if git::holds_folder(root, &base, &path) {
        problems.push(refusal(
            "commit-holds-the-unit",
            format!(
                "the commit {base} holds the folder {path} of the unit, so name a commit of the base branch that does not hold it"
            ),
        ));
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    let before = base_in(&root.join(&path));
    RealDisk
        .write(&root.join(&base_path), &format!("{base}\n"))
        .map_err(|error| {
            vec![refusal(
                "unwritable",
                format!("the new commit could not be written, and no file was changed: {error}"),
            )]
        })?;
    Ok(Rebased {
        name: unit,
        path,
        before,
        base,
    })
}
