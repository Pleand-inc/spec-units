use std::fs;
use std::path::Path;

use crate::check::{folders_in, Problem, BASE, OPEN};
use crate::git;

pub const SHARED_BRANCHES: [&str; 2] = ["develop", "main"];

pub struct Started {
    pub name: String,
    pub path: String,
    pub base: String,
    pub lacks: Vec<&'static str>,
}

#[must_use]
pub fn fits_as_a_name(name: &str) -> bool {
    let first = name.chars().next();
    let starts_well = matches!(first, Some(character) if character.is_ascii_alphanumeric());
    starts_well
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
        && !name.ends_with('.')
        && !name.contains("..")
}

fn left_after_removing(folder: &Path) -> Vec<String> {
    let base = folder.join(BASE);
    let mut left = Vec::new();
    if base.is_file() {
        if let Err(error) = fs::remove_file(&base) {
            left.push(format!("{}: {error}", base.display()));
        }
    }
    if folder.is_dir() {
        if let Err(error) = fs::remove_dir(folder) {
            left.push(format!("{}: {error}", folder.display()));
        }
    }
    left
}

pub fn start(root: &Path, name: &str) -> Result<Started, Vec<Problem>> {
    let path = format!("{OPEN}/{name}");
    if !fits_as_a_name(name) {
        return Err(vec![Problem::at(
            "name-unfit",
            OPEN,
            format!(
                "the name \"{name}\" does not fit a unit: a name starts with a letter or a digit and holds letters, digits, hyphens, underscores and single dots"
            ),
        )]);
    }

    let mut problems = Vec::new();
    let branch = git::branch(root);
    match &branch {
        None => problems.push(Problem::at(
            "no-branch",
            ".",
            "no branch is checked out here, and a unit is the work of one branch".to_string(),
        )),
        Some(branch) if SHARED_BRANCHES.contains(&branch.as_str()) => {
            problems.push(Problem::at(
                "shared-branch",
                ".",
                format!("the branch {branch} is shared, and a unit starts on a work branch"),
            ));
        }
        Some(_) => {}
    }

    let open = folders_in(&root.join(OPEN)).map_err(|error| {
        vec![Problem::at(
            "unreadable",
            OPEN,
            format!("the open units cannot be read: {error}"),
        )]
    })?;
    if open.iter().any(|unit| unit == name) {
        problems.push(
            Problem::at(
                "name-in-use",
                &path,
                format!("the folder {path} exists, so the name {name} is in use"),
            )
            .of_unit(name),
        );
    }
    for unit in &open {
        let branch = branch.as_deref().unwrap_or("of this checkout");
        problems.push(
            Problem::at(
                "branch-holds-a-unit",
                &format!("{OPEN}/{unit}"),
                format!("the branch {branch} already holds the open unit {unit}"),
            )
            .of_unit(unit),
        );
    }

    let base = git::head(root);
    if base.is_none() && branch.is_some() {
        problems.push(Problem::at(
            "no-commit",
            ".",
            "the branch holds no commit for the unit to begin at".to_string(),
        ));
    }
    let (Some(base), true) = (base, problems.is_empty()) else {
        return Err(problems);
    };

    let folder = root.join(&path);
    let written = fs::create_dir_all(&folder)
        .and_then(|()| fs::write(folder.join(BASE), format!("{base}\n")));
    if let Err(error) = written {
        let left = left_after_removing(&folder);
        let message = if left.is_empty() {
            format!("the folder of the unit cannot be made: {error}")
        } else {
            format!(
                "the folder of the unit cannot be made ({error}), and these could not be removed: {}",
                left.join("; ")
            )
        };
        return Err(vec![Problem::at("unwritable", &path, message)]);
    }

    Ok(Started {
        name: name.to_string(),
        path,
        base,
        lacks: vec!["a proposal", "a design", "a spec delta"],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_fits_when_a_folder_and_a_branch_can_carry_it() {
        for name in ["add-a-thing", "v2.1", "a", "fix_it", "2026-move"] {
            assert!(fits_as_a_name(name), "{name}");
        }
        for name in ["", "-x", ".x", "a/b", "a b", "a..b", "a.", "명세", "a\\b"] {
            assert!(!fits_as_a_name(name), "{name}");
        }
    }
}
