use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::check::{check, Problem, UnitRead, BASE, FILED, OPEN, SPECS, SPEC_FILE};
use crate::git;
use crate::plan::applied;
use crate::text::{printed, spec_of, Requirement};

pub trait Disk {
    fn write(&mut self, path: &Path, text: &str) -> io::Result<()>;
    fn remove(&mut self, path: &Path) -> io::Result<()>;
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
}

pub struct RealDisk;

impl Disk for RealDisk {
    fn write(&mut self, path: &Path, text: &str) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".spec-units-new");
        let fresh = path.with_file_name(name);
        fs::write(&fresh, text)
            .and_then(|_| fs::rename(&fresh, path))
            .inspect_err(|_| {
                let _ = fs::remove_file(&fresh);
            })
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

enum Undo {
    Restore(PathBuf, Option<String>),
    MoveBack(PathBuf, PathBuf),
    RemoveFolder(PathBuf),
}

fn folders_to_make(root: &Path, file: &Path) -> Vec<PathBuf> {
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

fn undo(done: Vec<Undo>) -> Vec<String> {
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

fn chosen<'a>(units: &'a [UnitRead], name: Option<&str>) -> Result<&'a UnitRead, Problem> {
    match name {
        Some(name) => units.iter().find(|unit| unit.name == name).ok_or_else(|| {
            Problem::at(
                "no-such-unit",
                &format!("{OPEN}/{name}"),
                format!("no open unit has the name {name}"),
            )
        }),
        None => match units {
            [unit] => Ok(unit),
            [] => Err(Problem::at(
                "no-open-unit",
                OPEN,
                "no unit is open here".to_string(),
            )),
            several => {
                let names: Vec<&str> = several.iter().map(|unit| unit.name.as_str()).collect();
                Err(Problem::at(
                    "several-open-units",
                    OPEN,
                    format!(
                        "several units are open here ({}), so name the one to apply",
                        names.join(", ")
                    ),
                ))
            }
        },
    }
}

fn same(before: Option<&Requirement>, now: Option<&Requirement>) -> bool {
    match (before, now) {
        (Some(before), Some(now)) => before.body == now.body,
        (None, None) => true,
        _ => false,
    }
}

pub fn apply(
    root: &Path,
    name: Option<&str>,
    date: &str,
    disk: &mut dyn Disk,
) -> Result<Applied, Vec<Problem>> {
    let report = check(root).map_err(|error| {
        vec![Problem::at(
            "unreadable",
            ".",
            format!("the specs and the units cannot be read: {error}"),
        )]
    })?;
    let unit = chosen(&report.units, name).map_err(|problem| vec![problem])?;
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
    let mut writes: Vec<(String, String)> = Vec::new();
    let mut changes = Vec::new();
    for read in &unit.deltas {
        let path = format!("{SPECS}/{}/{SPEC_FILE}", read.spec);
        let main = report.specs.iter().find(|spec| spec.name == read.spec);
        let before = git::file_at(root, &base, &path).map(|text| spec_of(&text).0);
        let targets = read.delta.renamed.iter().map(|rename| &rename.to);
        let touched = read
            .delta
            .renamed
            .iter()
            .map(|rename| &rename.from)
            .chain(
                read.delta
                    .removed
                    .iter()
                    .map(|requirement| &requirement.name),
            )
            .chain(
                read.delta
                    .modified
                    .iter()
                    .map(|requirement| &requirement.name)
                    .filter(|name| !targets.clone().any(|target| target == *name)),
            );
        for requirement in touched {
            let find = |requirements: &[Requirement]| {
                requirements
                    .iter()
                    .find(|candidate| &candidate.name == requirement)
                    .cloned()
            };
            let then = before.as_ref().and_then(|spec| find(&spec.requirements));
            let now = main.and_then(|spec| find(&spec.spec.requirements));
            if !same(then.as_ref(), now.as_ref()) {
                problems.push(
                    Problem::at(
                        "requirement-changed",
                        &read.path,
                        format!(
                            "the requirement \"{requirement}\" of the spec {} changed after the unit began at {base}",
                            read.spec
                        ),
                    )
                    .of_unit(&unit.name)
                    .of_spec(&read.spec)
                    .of_requirement(Some(requirement)),
                );
            }
        }
        let (result, _) = applied(&read.spec, main.map(|spec| &spec.spec), &read.delta);
        if let Some(result) = result {
            writes.push((path.clone(), printed(&result)));
            changes.push(SpecChange {
                name: read.spec.clone(),
                path,
                created: main.is_none(),
                added: read.delta.added.len(),
                modified: read.delta.modified.len(),
                removed: read.delta.removed.len(),
                renamed: read.delta.renamed.len(),
            });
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

    let mut done = Vec::new();
    let outcome = write_all(root, unit, &writes, &filed, disk, &mut done);
    if let Err((path, error)) = outcome {
        let mut problems = vec![Problem::at(
            "unwritable",
            &path,
            format!("the result could not be written, and no file was changed: {error}"),
        )
        .of_unit(&unit.name)];
        let failures = undo(done);
        if !failures.is_empty() {
            problems = vec![Problem::at(
                "half-written",
                &path,
                format!(
                    "the result could not be written ({error}), and these could not be put back: {}",
                    failures.join("; ")
                ),
            )
            .of_unit(&unit.name)];
        }
        return Err(problems);
    }

    Ok(Applied {
        unit: unit.name.clone(),
        filed,
        specs: changes,
    })
}

fn write_all(
    root: &Path,
    unit: &UnitRead,
    writes: &[(String, String)],
    filed: &str,
    disk: &mut dyn Disk,
    done: &mut Vec<Undo>,
) -> Result<(), (String, io::Error)> {
    for (path, text) in writes {
        let file = root.join(path);
        for folder in folders_to_make(root, &file).into_iter().rev() {
            done.push(Undo::RemoveFolder(folder));
        }
        let before = fs::read_to_string(&file).ok();
        done.push(Undo::Restore(file.clone(), before));
        disk.write(&file, text)
            .map_err(|error| (path.clone(), error))?;
    }

    let base_path = format!("{}/{BASE}", unit.path);
    let base_file = root.join(&base_path);
    let before = fs::read_to_string(&base_file).ok();
    done.push(Undo::Restore(base_file.clone(), before));
    disk.remove(&base_file)
        .map_err(|error| (base_path.clone(), error))?;

    let from = root.join(&unit.path);
    let to = root.join(filed);
    for folder in folders_to_make(root, &to).into_iter().rev() {
        done.push(Undo::RemoveFolder(folder));
    }
    done.push(Undo::MoveBack(from.clone(), to.clone()));
    disk.rename(&from, &to)
        .map_err(|error| (filed.to_string(), error))?;
    Ok(())
}
