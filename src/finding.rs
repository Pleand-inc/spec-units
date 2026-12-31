use std::fs;
use std::path::Path;

use crate::check::Problem;
use crate::day::is_a_day;
use crate::text::Fault;

pub const FINDINGS: &str = "findings";
const SUFFIX: &str = ".md";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Broken,
    Waiting,
}

impl Kind {
    #[must_use]
    pub fn of(word: &str) -> Option<Kind> {
        match word {
            "broken" => Some(Self::Broken),
            "waiting" => Some(Self::Waiting),
            _ => None,
        }
    }

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Broken => "broken",
            Self::Waiting => "waiting",
        }
    }
}

pub struct Sighting {
    pub kind: Kind,
    pub day: String,
    pub text: String,
}

impl Sighting {
    #[must_use]
    pub fn printed(&self) -> String {
        format!("- {} {}: {}", self.kind.word(), self.day, self.text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SightingRead {
    pub line: usize,
    pub kind: Kind,
}

#[must_use]
pub fn place_of(requirement: &str) -> String {
    requirement
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[must_use]
pub fn path_of(spec: &str, requirement: &str) -> String {
    path_at(spec, &place_of(requirement))
}

fn path_at(spec: &str, place: &str) -> String {
    format!("{FINDINGS}/{spec}/{place}{SUFFIX}")
}

#[must_use]
pub fn title_of(requirement: &str) -> String {
    format!("# {requirement}")
}

fn requirement_named_by(line: &str) -> Option<&str> {
    line.strip_prefix("# ")
        .map(str::trim)
        .filter(|requirement| !requirement.is_empty())
}

fn kind_seen_in(line: &str) -> Option<Kind> {
    let (kind, rest) = line.strip_prefix("- ")?.split_once(' ')?;
    let (day, text) = rest.split_once(": ")?;
    let is_whole = is_a_day(day) && !text.trim().is_empty();
    Kind::of(kind).filter(|_| is_whole)
}

fn sightings_in(text: &str, faults: &mut Vec<Fault>) -> Vec<SightingRead> {
    let mut sightings = Vec::new();
    for (index, text) in text.lines().enumerate().skip(1) {
        let line = index + 1;
        if let Some(kind) = kind_seen_in(text) {
            sightings.push(SightingRead { line, kind });
        } else if !text.trim().is_empty() {
            faults.push(Fault {
                line,
                message:
                    "the line is no sighting, which is `- <broken|waiting> <YYYY-MM-DD>: <text>`"
                        .to_string(),
            });
        }
    }
    sightings
}

pub struct FindingRead {
    pub spec: String,
    pub path: String,
    pub requirement: Option<String>,
    pub sightings: Vec<SightingRead>,
    pub faults: Vec<Problem>,
}

impl FindingRead {
    #[must_use]
    pub fn of_text(spec: &str, place: &str, text: &str) -> FindingRead {
        let mut faults = Vec::new();
        let requirement = text.lines().next().and_then(requirement_named_by);
        match requirement {
            None => faults.push(Fault {
                line: 1,
                message: "the first line is no title, which is `# <requirement>`".to_string(),
            }),
            Some(requirement) if place_of(requirement) != place => faults.push(Fault {
                line: 1,
                message: format!(
                    "the title names the requirement \"{requirement}\", whose finding is {}",
                    path_of(spec, requirement)
                ),
            }),
            Some(_) => {}
        }
        let sightings = sightings_in(text, &mut faults);
        let mut read = FindingRead {
            spec: spec.to_string(),
            path: path_at(spec, place),
            requirement: requirement.map(str::to_string),
            sightings,
            faults: Vec::new(),
        };
        read.faults = faults
            .into_iter()
            .map(|fault| read.unreadable(fault.message).on_line(Some(fault.line)))
            .collect();
        read
    }

    #[must_use]
    pub fn of_file(root: &Path, spec: &str, place: &str) -> FindingRead {
        let path = path_at(spec, place);
        match fs::read_to_string(root.join(&path)) {
            Ok(text) => FindingRead::of_text(spec, place, &text),
            Err(error) => {
                let mut read = FindingRead {
                    spec: spec.to_string(),
                    path,
                    requirement: None,
                    sightings: Vec::new(),
                    faults: Vec::new(),
                };
                read.faults =
                    vec![read.unreadable(format!("the finding cannot be read as text: {error}"))];
                read
            }
        }
    }

    #[must_use]
    pub fn at(path: &str, text: &str) -> Option<FindingRead> {
        let (spec, file) = path
            .strip_prefix(FINDINGS)?
            .strip_prefix('/')?
            .split_once('/')?;
        let place = place_named_by(file).filter(|place| !place.contains('/'))?;
        Some(FindingRead::of_text(spec, place, text))
    }

    #[must_use]
    pub fn problem(&self, kind: &'static str, message: String) -> Problem {
        Problem::at(kind, &self.path, message)
            .of_spec(&self.spec)
            .of_requirement(self.requirement.as_deref())
    }

    fn unreadable(&self, message: String) -> Problem {
        self.problem("finding-unreadable", message)
    }

    #[must_use]
    pub fn is_of(&self, spec: &str, requirement: &str) -> bool {
        self.spec == spec && self.requirement.as_deref() == Some(requirement)
    }

    #[must_use]
    pub fn line_of_the_first(&self, kind: Kind) -> Option<usize> {
        self.sightings
            .iter()
            .find(|sighting| sighting.kind == kind)
            .map(|sighting| sighting.line)
    }
}

#[must_use]
pub fn place_named_by(file: &str) -> Option<&str> {
    file.strip_suffix(SUFFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_the_letters_and_digits_of_a_name_in_lower_case_with_hyphens_between() {
        for (requirement, place) in [
            ("The tool greets by name", "the-tool-greets-by-name"),
            (
                "The page `a/b` opens: at once",
                "the-page-a-b-opens-at-once",
            ),
            ("`--json` prints version 4.", "json-prints-version-4"),
            ("주문 목록이 열린다", "주문-목록이-열린다"),
            ("ÉCOLE", "école"),
            ("...", ""),
        ] {
            assert_eq!(place_of(requirement), place);
        }
    }

    #[test]
    fn a_line_that_is_a_sighting_is_told_from_one_that_is_not() {
        for (line, kind) in [
            (
                "- broken 2026-12-30: Ada is greeted as ADA",
                Some(Kind::Broken),
            ),
            (
                "- waiting 2026-12-31: the log: not there",
                Some(Kind::Waiting),
            ),
            ("- fault 2026-12-31: x", None),
            ("- Broken 2026-12-31: x", None),
            ("- broken: x", None),
            ("- broken 2026-12-31", None),
            ("- broken 2026-12-31:", None),
            ("- broken 2026-12-31:  ", None),
            ("- broken 2026-12-1: x", None),
            ("  - broken 2026-12-31: x", None),
            ("* broken 2026-12-31: x", None),
        ] {
            assert_eq!(kind_seen_in(line), kind, "{line}");
        }
    }

    #[test]
    fn a_path_of_a_finding_is_told_from_one_in_another_place() {
        let read = FindingRead::at("findings/greeting/a.md", "# A\n").unwrap();
        assert_eq!((read.spec.as_str(), read.faults.len()), ("greeting", 0));
        for path in [
            "findings/a.md",
            "findings/greeting/old/a.md",
            "findings/greeting/a.txt",
            "findings-of-old/greeting/a.md",
        ] {
            assert!(FindingRead::at(path, "# A\n").is_none(), "{path}");
        }
    }

    #[test]
    fn a_printed_sighting_is_read_as_a_sighting_of_its_kind() {
        for kind in [Kind::Broken, Kind::Waiting] {
            let sighting = Sighting {
                kind,
                day: "2026-12-31".to_string(),
                text: "x".to_string(),
            };
            assert_eq!(kind_seen_in(&sighting.printed()), Some(kind));
        }
    }
}
