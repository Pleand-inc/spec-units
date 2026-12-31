use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::finding::{place_named_by, FindingRead, Kind, FINDINGS};
use crate::git;
use crate::plan::{applied, touched_by};
use crate::text::{delta_of, holds_a_review_that_ended, spec_of, Delta, Spec};

pub const SPECS: &str = "specs";
pub const OPEN: &str = "units/open";
pub const FILED: &str = "units/filed";
pub const SPEC_FILE: &str = "spec.md";
pub const PROPOSAL: &str = "proposal.md";
pub const DESIGN: &str = "design.md";
pub const BASE: &str = "base";
pub const TASKS: &str = "tasks.md";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub kind: &'static str,
    pub path: String,
    pub unit: Option<String>,
    pub spec: Option<String>,
    pub requirement: Option<String>,
    pub line: Option<usize>,
    pub message: String,
}

impl Problem {
    #[must_use]
    pub fn at(kind: &'static str, path: &str, message: String) -> Problem {
        Problem {
            kind,
            path: path.to_string(),
            unit: None,
            spec: None,
            requirement: None,
            line: None,
            message,
        }
    }

    #[must_use]
    pub fn of_unit(mut self, unit: &str) -> Problem {
        self.unit = Some(unit.to_string());
        self
    }

    #[must_use]
    pub fn of_spec(mut self, spec: &str) -> Problem {
        self.spec = Some(spec.to_string());
        self
    }

    #[must_use]
    pub fn of_requirement(mut self, requirement: Option<&str>) -> Problem {
        self.requirement = requirement.map(str::to_string);
        self
    }

    #[must_use]
    pub fn on_line(mut self, line: Option<usize>) -> Problem {
        self.line = line;
        self
    }

    #[must_use]
    pub fn printed(&self) -> String {
        match self.line {
            Some(line) => format!("{}:{}: {}", self.path, line, self.message),
            None => format!("{}: {}", self.path, self.message),
        }
    }
}

pub struct SpecRead {
    pub name: String,
    pub path: String,
    pub spec: Spec,
}

pub struct DeltaRead {
    pub spec: String,
    pub path: String,
    pub delta: Delta,
}

pub struct UnitRead {
    pub name: String,
    pub path: String,
    pub base: Option<String>,
    pub lacks: Vec<&'static str>,
    pub proposal: Option<String>,
    pub design: Option<String>,
    pub deltas: Vec<DeltaRead>,
}

pub struct Report {
    pub specs: Vec<SpecRead>,
    pub units: Vec<UnitRead>,
    pub findings: Vec<FindingRead>,
    pub problems: Vec<Problem>,
}

impl Report {
    #[must_use]
    pub fn count_of_requirements_seen(&self, kind: Kind) -> usize {
        self.findings
            .iter()
            .filter(|finding| {
                finding.faults.is_empty() && finding.line_of_the_first(kind).is_some()
            })
            .count()
    }
}

fn folders_in(folder: &Path) -> io::Result<Vec<String>> {
    names_in(folder, true)
}

pub fn open_units(root: &Path) -> Result<Vec<String>, Vec<Problem>> {
    folders_in(&root.join(OPEN)).map_err(|error| {
        vec![Problem::at(
            "unreadable",
            OPEN,
            format!("the open units cannot be read: {error}"),
        )]
    })
}

fn files_in(folder: &Path) -> io::Result<Vec<String>> {
    names_in(folder, false)
}

fn names_in(folder: &Path, folders: bool) -> io::Result<Vec<String>> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.path().is_dir() == folders {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

fn files_under(folder: &Path, prefix: &str, found: &mut Vec<String>) -> io::Result<()> {
    for name in files_in(folder)? {
        found.push(format!("{prefix}{name}"));
    }
    for name in folders_in(folder)? {
        files_under(&folder.join(&name), &format!("{prefix}{name}/"), found)?;
    }
    Ok(())
}

#[must_use]
pub fn is_a_box_to_tick(line: &str) -> bool {
    let line = line.trim_start();
    let after_digits = line.trim_start_matches(|character: char| character.is_ascii_digit());
    let rest = if after_digits.len() < line.len() {
        after_digits
            .strip_prefix(". ")
            .or_else(|| after_digits.strip_prefix(") "))
    } else {
        line.strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| line.strip_prefix("+ "))
    };
    let Some(rest) = rest else {
        return false;
    };
    let rest = rest.trim_start();
    ["[ ]", "[x]", "[X]"]
        .iter()
        .any(|mark| rest.starts_with(mark))
}

#[must_use]
pub fn base_of(text: &str) -> Option<String> {
    let commit = text.trim();
    let fits = (commit.len() == 40 || commit.len() == 64)
        && commit
            .chars()
            .all(|character| character.is_ascii_hexdigit());
    if fits {
        Some(commit.to_string())
    } else {
        None
    }
}

#[must_use]
pub fn base_in(folder: &Path) -> Option<String> {
    fs::read_to_string(folder.join(BASE))
        .ok()
        .and_then(|text| base_of(&text))
}

fn read_specs(root: &Path, problems: &mut Vec<Problem>) -> io::Result<Vec<SpecRead>> {
    let mut specs = Vec::new();
    for name in folders_in(&root.join(SPECS))? {
        let path = format!("{SPECS}/{name}/{SPEC_FILE}");
        let file = root.join(&path);
        if !file.is_file() {
            continue;
        }
        let (spec, faults) = spec_of(&fs::read_to_string(&file)?);
        for fault in faults {
            problems.push(
                Problem::at("spec-unreadable", &path, fault.message)
                    .of_spec(&name)
                    .on_line(Some(fault.line)),
            );
        }
        let mut seen: Vec<&str> = Vec::new();
        for requirement in &spec.requirements {
            if seen.contains(&requirement.name.as_str()) {
                problems.push(
                    Problem::at(
                        "requirement-twice",
                        &path,
                        format!(
                            "the spec holds the requirement \"{}\" twice",
                            requirement.name
                        ),
                    )
                    .of_spec(&name)
                    .of_requirement(Some(&requirement.name))
                    .on_line(Some(requirement.line)),
                );
            }
            seen.push(&requirement.name);
            let scenarios = requirement.scenarios();
            if scenarios.is_empty() {
                problems.push(
                    Problem::at(
                        "requirement-without-scenario",
                        &path,
                        format!("the requirement \"{}\" has no scenario", requirement.name),
                    )
                    .of_spec(&name)
                    .of_requirement(Some(&requirement.name))
                    .on_line(Some(requirement.line)),
                );
            }
            let mut names: Vec<&str> = Vec::new();
            for scenario in &scenarios {
                if names.contains(&scenario.name.as_str()) {
                    problems.push(
                        Problem::at(
                            "scenario-twice",
                            &path,
                            format!(
                                "the requirement \"{}\" holds the scenario \"{}\" twice",
                                requirement.name, scenario.name
                            ),
                        )
                        .of_spec(&name)
                        .of_requirement(Some(&requirement.name))
                        .on_line(Some(scenario.line)),
                    );
                }
                names.push(&scenario.name);
            }
        }
        specs.push(SpecRead { name, path, spec });
    }
    Ok(specs)
}

#[derive(Clone, Copy)]
enum Document {
    Proposal,
    Design,
}

impl Document {
    fn file(self) -> &'static str {
        match self {
            Self::Proposal => PROPOSAL,
            Self::Design => DESIGN,
        }
    }

    fn kind_of_its_lack(self) -> &'static str {
        match self {
            Self::Proposal => "lacks-proposal",
            Self::Design => "lacks-design",
        }
    }

    fn with_its_article(self) -> &'static str {
        match self {
            Self::Proposal => "a proposal",
            Self::Design => "a design",
        }
    }
}

struct UnitBeingRead {
    name: String,
    path: String,
    folder: PathBuf,
    lacks: Vec<&'static str>,
    problems: Vec<Problem>,
}

impl UnitBeingRead {
    fn document(&mut self, document: Document) -> Option<String> {
        let file = document.file();
        let name = &self.name;
        if !self.folder.join(file).is_file() {
            self.lacks.push(document.with_its_article());
            self.problems.push(
                Problem::at(
                    document.kind_of_its_lack(),
                    &self.path,
                    format!("the unit {name} lacks {file}"),
                )
                .of_unit(name),
            );
            return None;
        }
        let text = fs::read_to_string(self.folder.join(file)).ok();
        if text.is_none() {
            self.problems.push(
                Problem::at(
                    "document-unreadable",
                    &format!("{}/{file}", self.path),
                    format!("{file} of the unit {name} cannot be read as text"),
                )
                .of_unit(name),
            );
        }
        text
    }

    fn look_for_the_review_in(&mut self, design: &str) {
        if holds_a_review_that_ended(design) {
            return;
        }
        let name = &self.name;
        self.problems.push(
            Problem::at(
                "lacks-review",
                &format!("{}/{DESIGN}", self.path),
                format!(
                    "the design of the unit {name} holds no section `## Scenario review` with a line `Ended: <YYYY-MM-DDTHH:MM:SSZ>`"
                ),
            )
            .of_unit(name),
        );
    }

    fn base(&mut self) -> Option<String> {
        let base = base_in(&self.folder);
        if base.is_none() {
            let name = &self.name;
            self.problems.push(
                Problem::at(
                    "lacks-base",
                    &format!("{}/{BASE}", self.path),
                    format!("the unit {name} holds no commit that it began at"),
                )
                .of_unit(name),
            );
        }
        base
    }

    fn look_for_steps_to_tick(&mut self) -> io::Result<()> {
        let mut files = Vec::new();
        files_under(&self.folder, "", &mut files)?;
        for file in &files {
            let is_tasks = file == TASKS || file.ends_with(&format!("/{TASKS}"));
            let line = fs::read_to_string(self.folder.join(file))
                .ok()
                .and_then(|text| text.lines().position(is_a_box_to_tick));
            if is_tasks || line.is_some() {
                let name = &self.name;
                self.problems.push(
                    Problem::at(
                        "holds-tasks",
                        &format!("{}/{file}", self.path),
                        format!("the unit {name} holds a list of steps to tick"),
                    )
                    .of_unit(name)
                    .on_line(line.map(|index| index + 1)),
                );
            }
        }
        Ok(())
    }

    fn delta(&mut self, capability: String, specs: &[SpecRead]) -> io::Result<Option<DeltaRead>> {
        let path = format!("{}/{SPECS}/{capability}/{SPEC_FILE}", self.path);
        let file = self.folder.join(SPECS).join(&capability).join(SPEC_FILE);
        if !file.is_file() {
            return Ok(None);
        }
        let (delta, faults) = delta_of(&fs::read_to_string(&file)?);
        let readable = faults.is_empty();
        for fault in faults {
            self.problems.push(
                Problem::at("delta-unreadable", &path, fault.message)
                    .of_unit(&self.name)
                    .of_spec(&capability)
                    .on_line(Some(fault.line)),
            );
        }
        if readable {
            let main = specs
                .iter()
                .find(|spec| spec.name == capability)
                .map(|spec| &spec.spec);
            let (_, misfits) = applied(&capability, main, &delta);
            for misfit in misfits {
                self.problems.push(
                    Problem::at(misfit.kind, &path, misfit.message)
                        .of_unit(&self.name)
                        .of_spec(&capability)
                        .of_requirement(misfit.requirement.as_deref())
                        .on_line(misfit.line),
                );
            }
        }
        Ok(Some(DeltaRead {
            spec: capability,
            path,
            delta,
        }))
    }

    fn deltas(&mut self, specs: &[SpecRead]) -> io::Result<Vec<DeltaRead>> {
        let mut deltas = Vec::new();
        for capability in folders_in(&self.folder.join(SPECS))? {
            deltas.extend(self.delta(capability, specs)?);
        }
        if deltas.is_empty() {
            let name = &self.name;
            self.lacks.push("a spec delta");
            self.problems.push(
                Problem::at(
                    "lacks-delta",
                    &self.path,
                    format!("the unit {name} lacks a spec delta"),
                )
                .of_unit(name),
            );
        }
        Ok(deltas)
    }
}

fn read_unit(root: &Path, name: &str, specs: &[SpecRead]) -> io::Result<(UnitRead, Vec<Problem>)> {
    let path = format!("{OPEN}/{name}");
    let mut unit = UnitBeingRead {
        name: name.to_string(),
        folder: root.join(&path),
        path,
        lacks: Vec::new(),
        problems: Vec::new(),
    };
    let proposal = unit.document(Document::Proposal);
    let design = unit.document(Document::Design);
    if let Some(design) = &design {
        unit.look_for_the_review_in(design);
    }
    let base = unit.base();
    unit.look_for_steps_to_tick()?;
    let deltas = unit.deltas(specs)?;
    let read = UnitRead {
        name: unit.name,
        path: unit.path,
        base,
        lacks: unit.lacks,
        proposal,
        design,
        deltas,
    };
    Ok((read, unit.problems))
}

fn read_findings(root: &Path) -> io::Result<Vec<FindingRead>> {
    let mut findings = Vec::new();
    for spec in folders_in(&root.join(FINDINGS))? {
        for file in files_in(&root.join(FINDINGS).join(&spec))? {
            if let Some(place) = place_named_by(&file) {
                findings.push(FindingRead::of_file(root, &spec, place));
            }
        }
    }
    Ok(findings)
}

fn without_a_sighting(finding: &FindingRead) -> Option<Problem> {
    let requirement = finding.requirement.as_deref()?;
    let is_a_title_alone = finding.faults.is_empty() && finding.sightings.is_empty();
    is_a_title_alone.then(|| {
        finding
            .problem(
                "finding-without-sighting",
                format!("the finding of the requirement \"{requirement}\" holds no sighting"),
            )
            .on_line(Some(1))
    })
}

fn broken_without_its_requirement(finding: &FindingRead, specs: &[SpecRead]) -> Option<Problem> {
    let requirement = finding.requirement.as_deref()?;
    let line = finding.line_of_the_first(Kind::Broken)?;
    let is_held = specs
        .iter()
        .filter(|spec| spec.name == finding.spec)
        .any(|spec| spec.spec.holds(requirement));
    (!is_held).then(|| {
        finding
            .problem(
                "requirement-missing",
                format!(
                    "the requirement \"{requirement}\" is broken here, and the main spec {} does not hold it",
                    finding.spec
                ),
            )
            .on_line(Some(line))
    })
}

fn problems_of_the_findings(findings: &[FindingRead], specs: &[SpecRead]) -> Vec<Problem> {
    findings
        .iter()
        .flat_map(|finding| {
            let mut problems = finding.faults.clone();
            problems.extend(without_a_sighting(finding));
            problems.extend(broken_without_its_requirement(finding, specs));
            problems
        })
        .collect()
}

fn findings_at(root: &Path, commit: &str) -> Vec<FindingRead> {
    git::files_at(root, commit, FINDINGS)
        .iter()
        .filter_map(|path| FindingRead::at(path, &git::file_at(root, commit, path)?))
        .collect()
}

impl UnitRead {
    fn touches(&self, spec: &str, requirement: &str) -> bool {
        self.deltas
            .iter()
            .filter(|read| read.spec == spec)
            .any(|read| touched_by(&read.delta).contains(&requirement))
    }

    fn problem_of_a_removal(&self, before: &FindingRead) -> Problem {
        let name = &self.name;
        let base = self.base.as_deref().unwrap_or_default();
        before
            .problem(
                "finding-removed",
                format!(
                    "the finding held a sighting of the kind `broken` at {base}, where the unit {name} began, and holds none now: put the sighting back, change the requirement in a delta, or, when the base branch settled the finding and this branch took that in, run `spec-units rebase {name} --onto <commit>` with a commit of the base branch"
                ),
            )
            .of_unit(name)
    }
}

fn removals_without_a_delta(
    root: &Path,
    units: &[UnitRead],
    findings: &[FindingRead],
) -> Vec<Problem> {
    let is_left_out = |before: &FindingRead| {
        let Some(requirement) = before.requirement.as_deref() else {
            return false;
        };
        let is_broken = |finding: &FindingRead| finding.line_of_the_first(Kind::Broken).is_some();
        let is_broken_now = findings
            .iter()
            .any(|finding| finding.is_of(&before.spec, requirement) && is_broken(finding));
        let is_touched = units
            .iter()
            .any(|unit| unit.touches(&before.spec, requirement));
        is_broken(before) && !is_broken_now && !is_touched
    };
    let mut problems = Vec::new();
    for unit in units {
        let before = unit.base.as_deref().map(|base| findings_at(root, base));
        problems.extend(
            before
                .unwrap_or_default()
                .iter()
                .filter(|before| is_left_out(before))
                .map(|before| unit.problem_of_a_removal(before)),
        );
    }
    problems
}

pub fn check(root: &Path) -> io::Result<Report> {
    let mut problems = Vec::new();
    let specs = read_specs(root, &mut problems)?;
    let mut units = Vec::new();
    for name in folders_in(&root.join(OPEN))? {
        let (unit, found) = read_unit(root, &name, &specs)?;
        units.push(unit);
        problems.extend(found);
    }
    let findings = read_findings(root)?;
    problems.extend(problems_of_the_findings(&findings, &specs));
    problems.extend(removals_without_a_delta(root, &units, &findings));
    Ok(Report {
        specs,
        units,
        findings,
        problems,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_is_a_box_to_tick_is_told_from_one_that_is_not() {
        for line in [
            "- [ ] do it",
            "- [x] done",
            "  * [X] done",
            "+ [ ] do it",
            "1. [ ] do it",
            "12) [x] done",
            "-  [ ] do it",
        ] {
            assert!(is_a_box_to_tick(line), "{line}");
        }
        for line in [
            "- a line with [ ] inside",
            "a box `- [ ]` in a sentence",
            "- [link](there)",
            "[ ] no marker",
            "1.[ ] no space",
            "- [y] other letter",
            "",
        ] {
            assert!(!is_a_box_to_tick(line), "{line}");
        }
    }

    #[test]
    fn a_base_is_a_whole_commit_id() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(base_of(&format!("{commit}\n")), Some(commit.to_string()));
        assert_eq!(base_of("0123abc"), None);
        assert_eq!(base_of(""), None);
        assert_eq!(base_of(&commit.replace('0', "g")), None);
    }
}
