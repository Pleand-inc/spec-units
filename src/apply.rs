use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::check::{check, DeltaRead, Problem, BASE, FILED, OPEN, SPECS, SPEC_FILE};
use crate::finding::{FindingRead, Kind};
use crate::git;
use crate::plan::{applied, touched_by};
use crate::text::{printed, spec_of, Delta, Spec};

pub trait Disk {
    fn write(&mut self, path: &Path, text: &str) -> io::Result<()>;
    fn remove(&mut self, path: &Path) -> io::Result<()>;
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
}

pub struct RealDisk;

fn with_the_new_file_removed(fresh: &Path, error: io::Error) -> io::Error {
    if !fresh.exists() {
        return error;
    }
    match fs::remove_file(fresh) {
        Ok(()) => error,
        Err(removal) => io::Error::new(
            error.kind(),
            format!(
                "{error}, and the new file {} could not be removed: {removal}",
                fresh.display()
            ),
        ),
    }
}

impl Disk for RealDisk {
    fn write(&mut self, path: &Path, text: &str) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".spec-units-new");
        let fresh = path.with_file_name(name);
        fs::write(&fresh, text)
            .and_then(|()| fs::rename(&fresh, path))
            .map_err(|error| with_the_new_file_removed(&fresh, error))
    }

    fn remove(&mut self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::rename(from, to)
    }
}

pub struct SpecChange {
    pub name: String,
    pub path: String,
    pub created: bool,
    pub added: usize,
    pub modified: usize,
    pub removed: usize,
    pub renamed: usize,
}

pub struct Applied {
    pub unit: String,
    pub filed: String,
    pub specs: Vec<SpecChange>,
}

pub(crate) enum Undo {
    Restore(PathBuf, Option<String>),
    MoveBack(PathBuf, PathBuf),
    RemoveFolder(PathBuf),
}

pub(crate) fn folders_to_make(root: &Path, file: &Path) -> Vec<PathBuf> {
    let mut missing = Vec::new();
    let mut folder = file.parent();
    while let Some(current) = folder {
        if current == root || current.is_dir() {
            break;
        }
        missing.push(current.to_path_buf());
        folder = current.parent();
    }
    missing
}

pub(crate) fn undo(done: Vec<Undo>) -> Vec<String> {
    let mut failures = Vec::new();
    for step in done.into_iter().rev() {
        let (path, result) = match step {
            Undo::Restore(path, Some(text)) => {
                let result = fs::write(&path, text);
                (path, result)
            }
            Undo::Restore(path, None) => {
                let result = if path.exists() {
                    fs::remove_file(&path)
                } else {
                    Ok(())
                };
                (path, result)
            }
            Undo::MoveBack(from, to) => {
                let result = if to.exists() {
                    fs::rename(&to, &from)
                } else {
                    Ok(())
                };
                (from, result)
            }
            Undo::RemoveFolder(path) => {
                let result = if path.is_dir() {
                    fs::remove_dir(&path)
                } else {
                    Ok(())
                };
                (path, result)
            }
        };
        if let Err(error) = result {
            failures.push(format!("{}: {error}", path.display()));
        }
    }
    failures
}

fn the_one_open<Unit>(
    units: Vec<Unit>,
    name_of: impl Fn(&Unit) -> &str,
) -> Result<Unit, Vec<Problem>> {
    let names: Vec<String> = units.iter().map(|unit| name_of(unit).to_string()).collect();
    let mut units = units.into_iter();
    match (units.next(), units.next()) {
        (Some(unit), None) => Ok(unit),
        (None, _) => Err(vec![Problem::at(
            "no-open-unit",
            OPEN,
            "no unit is open here".to_string(),
        )]),
        (Some(_), Some(_)) => Err(vec![Problem::at(
            "several-open-units",
            OPEN,
            format!(
                "several units are open here ({}), so name one of them after the command",
                names.join(", ")
            ),
        )]),
    }
}

pub fn chosen<Unit>(
    units: Vec<Unit>,
    name: Option<&str>,
    name_of: impl Fn(&Unit) -> &str,
) -> Result<Unit, Vec<Problem>> {
    let Some(name) = name else {
        return the_one_open(units, name_of);
    };
    units
        .into_iter()
        .find(|unit| name_of(unit) == name)
        .ok_or_else(|| {
            vec![Problem::at(
                "no-such-unit",
                &format!("{OPEN}/{name}"),
                format!("no open unit has the name {name}"),
            )]
        })
}

fn body_in(spec: Option<&Spec>, name: &str) -> Option<String> {
    spec?
        .requirements
        .iter()
        .find(|requirement| requirement.name == name)
        .map(|requirement| requirement.body.clone())
}

fn changed_since(before: Option<&Spec>, main: Option<&Spec>, delta: &Delta) -> Vec<String> {
    touched_by(delta)
        .into_iter()
        .filter(|name| body_in(before, name) != body_in(main, name))
        .map(str::to_string)
        .collect()
}

fn left_broken_by(read: &DeltaRead, findings: &[FindingRead]) -> Vec<Problem> {
    touched_by(&read.delta)
        .into_iter()
        .filter_map(|name| {
            let finding = findings
                .iter()
                .find(|finding| finding.is_of(&read.spec, name))?;
            let line = finding.line_of_the_first(Kind::Broken)?;
            let message = format!(
                "the requirement \"{name}\" of the spec {} is broken: mend the fault, and take each sighting of the kind `broken` out of the finding, or remove the file when no other sighting is in it",
                read.spec
            );
            Some(finding.problem("requirement-broken", message).on_line(Some(line)))
        })
        .collect()
}

fn change_of_a_spec(read: &DeltaRead, path: String, created: bool) -> SpecChange {
    SpecChange {
        name: read.spec.clone(),
        path,
        created,
        added: read.delta.added.len(),
        modified: read.delta.modified.len(),
        removed: read.delta.removed.len(),
        renamed: read.delta.renamed.len(),
    }
}

pub struct Change {
    root: PathBuf,
    unit: String,
    path_of_the_unit: String,
    filed: String,
    writes: Vec<(String, String)>,
    specs: Vec<SpecChange>,
}

pub fn change_of(root: &Path, name: Option<&str>, date: &str) -> Result<Change, Vec<Problem>> {
    let report = check(root).map_err(|error| {
        vec![Problem::at(
            "unreadable",
            ".",
            format!("the specs and the units cannot be read: {error}"),
        )]
    })?;
    let unit = chosen(report.units, name, |unit| &unit.name)?;
    if !report.problems.is_empty() {
        return Err(report.problems);
    }

    let base = unit.base.clone().unwrap_or_default();
    if !git::holds_commit(root, &base) {
        return Err(vec![Problem::at(
            "base-unknown",
            &format!("{}/{BASE}", unit.path),
            format!("the commit {base} that the unit began at is not in this repository"),
        )
        .of_unit(&unit.name)]);
    }

    let mut problems = Vec::new();
    let mut writes = Vec::new();
    let mut specs = Vec::new();
    for read in &unit.deltas {
        let path = format!("{SPECS}/{}/{SPEC_FILE}", read.spec);
        let main = report
            .specs
            .iter()
            .find(|spec| spec.name == read.spec)
            .map(|spec| &spec.spec);
        let before = git::file_at(root, &base, &path).map(|text| spec_of(&text).0);
        for requirement in changed_since(before.as_ref(), main, &read.delta) {
            problems.push(
                Problem::at(
                    "requirement-changed",
                    &read.path,
                    format!(
                        "the requirement \"{requirement}\" of the spec {} changed after the unit began at {base}: write the delta again on the text of the main spec, then run `spec-units rebase {} --onto <commit>` with a commit of the base branch that holds that text",
                        read.spec, unit.name
                    ),
                )
                .of_unit(&unit.name)
                .of_spec(&read.spec)
                .of_requirement(Some(&requirement)),
            );
        }
        problems.extend(
            left_broken_by(read, &report.findings)
                .into_iter()
                .map(|problem| problem.of_unit(&unit.name)),
        );
        if let (Some(result), _) = applied(&read.spec, main, &read.delta) {
            writes.push((path.clone(), printed(&result)));
            specs.push(change_of_a_spec(read, path, main.is_none()));
        }
    }

    let filed = format!("{FILED}/{date}-{}", unit.name);
    if root.join(&filed).exists() {
        problems.push(
            Problem::at(
                "filed-exists",
                &filed,
                format!("the folder {filed} exists, so the unit cannot be filed there"),
            )
            .of_unit(&unit.name),
        );
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Change {
        root: root.to_path_buf(),
        unit: unit.name,
        path_of_the_unit: unit.path,
        filed,
        writes,
        specs,
    })
}

impl Change {
    fn write_all(
        &self,
        disk: &mut dyn Disk,
        done: &mut Vec<Undo>,
    ) -> Result<(), (String, io::Error)> {
        for (path, text) in &self.writes {
            let file = self.root.join(path);
            for folder in folders_to_make(&self.root, &file).into_iter().rev() {
                done.push(Undo::RemoveFolder(folder));
            }
            let before = fs::read_to_string(&file).ok();
            done.push(Undo::Restore(file.clone(), before));
            disk.write(&file, text)
                .map_err(|error| (path.clone(), error))?;
        }

        let base_path = format!("{}/{BASE}", self.path_of_the_unit);
        let base_file = self.root.join(&base_path);
        let before = fs::read_to_string(&base_file).ok();
        done.push(Undo::Restore(base_file.clone(), before));
        disk.remove(&base_file)
            .map_err(|error| (base_path.clone(), error))?;

        let from = self.root.join(&self.path_of_the_unit);
        let to = self.root.join(&self.filed);
        for folder in folders_to_make(&self.root, &to).into_iter().rev() {
            done.push(Undo::RemoveFolder(folder));
        }
        done.push(Undo::MoveBack(from.clone(), to.clone()));
        disk.rename(&from, &to)
            .map_err(|error| (self.filed.clone(), error))?;
        Ok(())
    }

    pub fn written(self, disk: &mut dyn Disk) -> Result<Applied, Vec<Problem>> {
        let mut done = Vec::new();
        if let Err((path, error)) = self.write_all(disk, &mut done) {
            let failures = undo(done);
            let problem = if failures.is_empty() {
                Problem::at(
                    "unwritable",
                    &path,
                    format!("the result could not be written, and no file was changed: {error}"),
                )
            } else {
                Problem::at(
                    "half-written",
                    &path,
                    format!(
                        "the result could not be written ({error}), and these could not be put back: {}",
                        failures.join("; ")
                    ),
                )
            };
            return Err(vec![problem.of_unit(&self.unit)]);
        }
        Ok(Applied {
            unit: self.unit,
            filed: self.filed,
            specs: self.specs,
        })
    }
}

pub fn apply(root: &Path, name: Option<&str>, date: &str) -> Result<Applied, Vec<Problem>> {
    change_of(root, name, date)?.written(&mut RealDisk)
}
