use std::fs;
use std::io;
use std::path::Path;

use crate::apply::{folders_to_make, undo, Disk, RealDisk, Undo};
use crate::check::{Problem, SPECS, SPEC_FILE};
use crate::finding::{path_of, place_of, title_of, FindingRead, Kind, Sighting, FINDINGS};
use crate::start::fits_as_a_name;
use crate::text::{spec_of, Spec};

pub struct Subject {
    pub spec: String,
    pub requirement: String,
}

pub struct Found {
    pub subject: Subject,
    pub path: String,
    pub created: bool,
    pub sightings: usize,
}

#[must_use]
pub fn holds_a_line_break(text: &str) -> bool {
    text.contains(['\n', '\r'])
}

fn refused_for(problems: Vec<Problem>) -> Result<(), Vec<Problem>> {
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

impl Subject {
    #[must_use]
    pub fn of(spec: &str, requirement: &str) -> Subject {
        Subject {
            spec: spec.to_string(),
            requirement: requirement.trim().to_string(),
        }
    }

    fn path(&self) -> String {
        path_of(&self.spec, &self.requirement)
    }

    fn named_in(&self, problem: Problem) -> Problem {
        problem
            .of_spec(&self.spec)
            .of_requirement(Some(&self.requirement))
    }

    fn refusal(&self, kind: &'static str, message: String) -> Problem {
        self.named_in(Problem::at(kind, &self.path(), message))
    }

    fn unfit(&self, message: String) -> Problem {
        self.named_in(Problem::at("name-unfit", FINDINGS, message))
    }

    fn look_at_the_names(&self) -> Result<(), Vec<Problem>> {
        let mut problems = Vec::new();
        if !fits_as_a_name(&self.spec) {
            problems.push(self.unfit(format!(
                "the name \"{}\" does not fit a spec: a name starts with a letter or a digit and holds letters, digits, hyphens, underscores and single dots",
                self.spec
            )));
        }
        if holds_a_line_break(&self.requirement) {
            problems.push(self.unfit("the name of the requirement holds a line break".to_string()));
        } else if place_of(&self.requirement).is_empty() {
            problems.push(self.unfit(format!(
                "the name \"{}\" of the requirement holds no letter and no digit, so it gives no file",
                self.requirement
            )));
        }
        refused_for(problems)
    }

    fn main_spec(&self, root: &Path) -> Result<Option<Spec>, Vec<Problem>> {
        let path = format!("{SPECS}/{}/{SPEC_FILE}", self.spec);
        let file = root.join(&path);
        if !file.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(file).map_err(|error| {
            let message = format!("the main spec cannot be read as text: {error}");
            vec![Problem::at("unreadable", &path, message).of_spec(&self.spec)]
        })?;
        let (spec, faults) = spec_of(&text);
        let problems = faults
            .into_iter()
            .map(|fault| {
                Problem::at("spec-unreadable", &path, fault.message)
                    .of_spec(&self.spec)
                    .on_line(Some(fault.line))
            })
            .collect();
        refused_for(problems).map(|()| Some(spec))
    }

    fn finding(&self, root: &Path) -> Result<Option<FindingRead>, Vec<Problem>> {
        if !root.join(self.path()).is_file() {
            return Ok(None);
        }
        let read = FindingRead::of_file(root, &self.spec, &place_of(&self.requirement));
        refused_for(read.faults.clone())?;
        let other = read
            .requirement
            .as_deref()
            .filter(|named| *named != self.requirement);
        if let Some(other) = other {
            return Err(vec![self.in_use_by(other).on_line(Some(1))]);
        }
        Ok(Some(read))
    }

    fn missing(&self) -> Problem {
        self.refusal(
            "requirement-missing",
            format!(
                "the main spec {} does not hold the requirement \"{}\", so it cannot be broken: name one that the spec holds, or give the kind `waiting`",
                self.spec, self.requirement
            ),
        )
    }

    fn in_use_by(&self, other: &str) -> Problem {
        self.refusal(
            "name-in-use",
            format!(
                "the file is the place of the requirement \"{other}\", and the requirement \"{}\" gives the same place",
                self.requirement
            ),
        )
    }

    fn use_of_the_place_by(&self, spec: &Spec) -> Option<Problem> {
        let place = place_of(&self.requirement);
        spec.requirements
            .iter()
            .find(|held| place_of(&held.name) == place)
            .map(|held| self.in_use_by(&held.name))
    }

    fn unwritable(&self, message: String) -> Vec<Problem> {
        vec![self.refusal("unwritable", message)]
    }

    fn write(&self, root: &Path, text: &str) -> Result<(), Vec<Problem>> {
        let file = root.join(self.path());
        let made = folders_to_make(root, &file)
            .into_iter()
            .rev()
            .map(Undo::RemoveFolder)
            .collect();
        RealDisk.write(&file, text).map_err(|error| {
            let failures = undo(made);
            self.unwritable(if failures.is_empty() {
                format!("the finding could not be written, and no file was changed: {error}")
            } else {
                format!(
                    "the finding could not be written ({error}), and these could not be removed: {}",
                    failures.join("; ")
                )
            })
        })
    }
}

fn with_one_more(text: &str, sighting: &Sighting) -> String {
    let break_after_the_last_line = if text.ends_with('\n') { "" } else { "\n" };
    format!("{text}{break_after_the_last_line}{}\n", sighting.printed())
}

fn text_before(root: &Path, subject: &Subject, is_there: bool) -> io::Result<String> {
    if is_there {
        fs::read_to_string(root.join(subject.path()))
    } else {
        Ok(format!("{}\n\n", title_of(&subject.requirement)))
    }
}

pub fn find(root: &Path, subject: Subject, sighting: &Sighting) -> Result<Found, Vec<Problem>> {
    subject.look_at_the_names()?;
    let spec = subject.main_spec(root)?;
    let is_held = spec
        .as_ref()
        .is_some_and(|spec| spec.holds(&subject.requirement));
    if sighting.kind == Kind::Broken && !is_held {
        return Err(vec![subject.missing()]);
    }
    let finding = subject.finding(root)?;
    let used = spec
        .filter(|_| !is_held)
        .and_then(|spec| subject.use_of_the_place_by(&spec));
    if let Some(problem) = used {
        return Err(vec![problem.on_line(finding.map(|_| 1))]);
    }

    let before = text_before(root, &subject, finding.is_some())
        .map_err(|error| subject.unwritable(format!("the finding could not be read: {error}")))?;
    subject.write(root, &with_one_more(&before, sighting))?;
    Ok(Found {
        path: subject.path(),
        created: finding.is_none(),
        sightings: finding.map_or(0, |read| read.sightings.len()) + 1,
        subject,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sighting_follows_the_last_line_whether_or_not_a_line_break_ends_it() {
        let sighting = Sighting {
            kind: Kind::Broken,
            day: "2026-12-31".to_string(),
            text: "x".to_string(),
        };
        for before in [
            "# A\n\n- waiting 2026-12-30: y",
            "# A\n\n- waiting 2026-12-30: y\n",
        ] {
            assert_eq!(
                with_one_more(before, &sighting),
                "# A\n\n- waiting 2026-12-30: y\n- broken 2026-12-31: x\n"
            );
        }
    }
}
