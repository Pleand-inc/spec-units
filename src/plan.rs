use apply_core::{added, modified, position, removed, renamed, Entry};

use crate::text::{head_of_a_new_spec, head_with_purpose, Delta, Requirement, Spec};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub kind: &'static str,
    pub requirement: Option<String>,
    pub line: Option<usize>,
    pub message: String,
}

#[derive(Default)]
struct Names(Vec<String>);

impl Names {
    fn id(&mut self, name: &str) -> usize {
        match self.0.iter().position(|known| known == name) {
            Some(id) => id,
            None => {
                self.0.push(name.to_string());
                self.0.len() - 1
            }
        }
    }
}

fn finding(kind: &'static str, name: &str, line: usize, message: String) -> Finding {
    Finding {
        kind,
        requirement: Some(name.to_string()),
        line: Some(line),
        message,
    }
}

fn missing(name: &str, line: usize, act: &str) -> Finding {
    finding(
        "requirement-missing",
        name,
        line,
        format!("the delta {act} the requirement \"{name}\", which the main spec does not hold"),
    )
}

fn exists(name: &str, line: usize, act: &str) -> Finding {
    finding(
        "requirement-exists",
        name,
        line,
        format!("the delta {act} the requirement \"{name}\", which the main spec already holds"),
    )
}

fn without_scenario(requirement: &Requirement) -> Option<Finding> {
    if requirement.scenarios().is_empty() {
        Some(finding(
            "requirement-without-scenario",
            &requirement.name,
            requirement.line,
            format!(
                "the requirement \"{}\" of the delta has no scenario",
                requirement.name
            ),
        ))
    } else {
        None
    }
}

pub fn applied(
    capability: &str,
    main: Option<&Spec>,
    delta: &Delta,
) -> (Option<Spec>, Vec<Finding>) {
    let mut findings = Vec::new();
    let mut names = Names::default();
    let mut bodies: Vec<String> = Vec::new();
    let mut entries: Vec<Entry> = Vec::new();
    if let Some(main) = main {
        for requirement in &main.requirements {
            bodies.push(requirement.body.clone());
            entries.push(Entry {
                name: names.id(&requirement.name),
                body: bodies.len() - 1,
            });
        }
    }

    for rename in &delta.renamed {
        let from = names.id(&rename.from);
        let to = names.id(&rename.to);
        if position(&entries, from).is_none() {
            findings.push(missing(&rename.from, rename.line, "renames"));
        } else if position(&entries, to).is_some() {
            findings.push(exists(&rename.to, rename.line, "renames another to"));
        } else {
            entries = renamed(&entries, from, to);
        }
    }

    for requirement in &delta.removed {
        let name = names.id(&requirement.name);
        if position(&entries, name).is_none() {
            findings.push(missing(&requirement.name, requirement.line, "removes"));
        } else {
            entries = removed(&entries, name);
        }
    }

    let mut changed: Vec<usize> = Vec::new();
    for requirement in &delta.modified {
        let name = names.id(&requirement.name);
        findings.extend(without_scenario(requirement));
        if changed.contains(&name) {
            findings.push(finding(
                "requirement-twice",
                &requirement.name,
                requirement.line,
                format!(
                    "the delta modifies the requirement \"{}\" twice",
                    requirement.name
                ),
            ));
        } else if position(&entries, name).is_none() {
            findings.push(missing(&requirement.name, requirement.line, "modifies"));
        } else {
            changed.push(name);
            bodies.push(requirement.body.clone());
            entries = modified(&entries, name, bodies.len() - 1);
        }
    }

    for requirement in &delta.added {
        let name = names.id(&requirement.name);
        findings.extend(without_scenario(requirement));
        if position(&entries, name).is_some() {
            findings.push(exists(&requirement.name, requirement.line, "adds"));
        } else {
            bodies.push(requirement.body.clone());
            entries = added(
                &entries,
                Entry {
                    name,
                    body: bodies.len() - 1,
                },
            );
        }
    }

    let head = match (main, &delta.purpose) {
        (Some(main), Some(purpose)) => head_with_purpose(&main.head, purpose),
        (Some(main), None) => main.head.clone(),
        (None, Some(purpose)) => head_of_a_new_spec(capability, purpose),
        (None, None) => {
            findings.push(Finding {
                kind: "purpose-missing",
                requirement: None,
                line: None,
                message: format!("the delta makes the spec {capability} and gives it no Purpose"),
            });
            String::new()
        }
    };

    if !findings.is_empty() {
        return (None, findings);
    }

    let requirements = entries
        .iter()
        .map(|entry| Requirement {
            name: names.0[entry.name].clone(),
            body: bodies[entry.body].clone(),
            line: 0,
            body_line: 0,
        })
        .collect();
    let tail = main.map(|main| main.tail.clone()).unwrap_or_default();
    (
        Some(Spec {
            head,
            requirements,
            tail,
        }),
        findings,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{delta_of, printed, spec_of};

    const MAIN: &str = "# widgets\n\n## Purpose\n\nStates what a widget does.\n\n## Requirements\n\n### Requirement: A widget turns\n\nA widget turns.\n\n#### Scenario: A push\n\n- **WHEN** pushed\n- **THEN** it turns\n\n### Requirement: A widget stops\n\nA widget stops.\n\n#### Scenario: A hold\n\n- **WHEN** held\n- **THEN** it stops\n\n### Requirement: A widget hums\n\nA widget hums.\n\n#### Scenario: A hum\n\n- **WHEN** on\n- **THEN** it hums\n";

    fn main() -> Spec {
        spec_of(MAIN).0
    }

    fn kinds(findings: &[Finding]) -> Vec<&'static str> {
        findings.iter().map(|finding| finding.kind).collect()
    }

    #[test]
    fn a_delta_renames_removes_modifies_and_adds_in_that_order() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: A widget glows\n\nA widget glows.\n\n#### Scenario: A glow\n\n- **WHEN** dark\n- **THEN** it glows\n\n## MODIFIED Requirements\n\n### Requirement: A widget spins\n\nA widget spins fast.\n\n#### Scenario: A push\n\n- **WHEN** pushed\n- **THEN** it spins fast\n\n## REMOVED Requirements\n\n### Requirement: A widget stops\n\n## RENAMED Requirements\n\n- FROM: `### Requirement: A widget turns`\n- TO: `### Requirement: A widget spins`\n").0;
        let (spec, findings) = applied("widgets", Some(&main()), &delta);
        assert_eq!(findings, Vec::new());
        assert_eq!(
            printed(&spec.unwrap()),
            "# widgets\n\n## Purpose\n\nStates what a widget does.\n\n## Requirements\n\n### Requirement: A widget spins\n\nA widget spins fast.\n\n#### Scenario: A push\n\n- **WHEN** pushed\n- **THEN** it spins fast\n\n### Requirement: A widget hums\n\nA widget hums.\n\n#### Scenario: A hum\n\n- **WHEN** on\n- **THEN** it hums\n\n### Requirement: A widget glows\n\nA widget glows.\n\n#### Scenario: A glow\n\n- **WHEN** dark\n- **THEN** it glows\n"
        );
    }

    #[test]
    fn a_rename_alone_keeps_the_text_and_the_scenarios() {
        let delta =
            delta_of("## RENAMED Requirements\n\n- FROM: A widget stops\n- TO: A widget halts\n").0;
        let (spec, _) = applied("widgets", Some(&main()), &delta);
        assert_eq!(
            printed(&spec.unwrap()),
            MAIN.replace("Requirement: A widget stops", "Requirement: A widget halts")
        );
    }

    #[test]
    fn a_delta_that_names_a_requirement_the_main_spec_lacks_is_refused() {
        let delta = delta_of("## MODIFIED Requirements\n\n### Requirement: Absent one\n\nT.\n\n#### Scenario: S\n\n- x\n\n## REMOVED Requirements\n\n### Requirement: Absent two\n\n## RENAMED Requirements\n\n- FROM: Absent three\n- TO: Other\n").0;
        let (spec, findings) = applied("widgets", Some(&main()), &delta);
        assert!(spec.is_none());
        assert_eq!(
            kinds(&findings),
            vec![
                "requirement-missing",
                "requirement-missing",
                "requirement-missing"
            ]
        );
        let named: Vec<&str> = findings
            .iter()
            .map(|finding| finding.requirement.as_deref().unwrap())
            .collect();
        assert_eq!(named, vec!["Absent three", "Absent two", "Absent one"]);
    }

    #[test]
    fn a_delta_that_adds_a_requirement_the_main_spec_holds_is_refused() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: A widget hums\n\nT.\n\n#### Scenario: S\n\n- x\n").0;
        let (spec, findings) = applied("widgets", Some(&main()), &delta);
        assert!(spec.is_none());
        assert_eq!(kinds(&findings), vec!["requirement-exists"]);
        assert_eq!(findings[0].requirement.as_deref(), Some("A widget hums"));
    }

    #[test]
    fn a_rename_to_a_name_in_use_is_refused() {
        let delta =
            delta_of("## RENAMED Requirements\n\n- FROM: A widget turns\n- TO: A widget hums\n").0;
        let (_, findings) = applied("widgets", Some(&main()), &delta);
        assert_eq!(kinds(&findings), vec!["requirement-exists"]);
    }

    #[test]
    fn a_requirement_of_a_delta_without_a_scenario_is_refused() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: Bare new\n\nT.\n\n## MODIFIED Requirements\n\n### Requirement: A widget hums\n\nT.\n").0;
        let (_, findings) = applied("widgets", Some(&main()), &delta);
        assert_eq!(
            kinds(&findings),
            vec![
                "requirement-without-scenario",
                "requirement-without-scenario"
            ]
        );
    }

    #[test]
    fn a_requirement_modified_twice_is_refused() {
        let block = "### Requirement: A widget hums\n\nT.\n\n#### Scenario: S\n\n- x\n";
        let delta = delta_of(&format!("## MODIFIED Requirements\n\n{block}\n{block}")).0;
        let (_, findings) = applied("widgets", Some(&main()), &delta);
        assert_eq!(kinds(&findings), vec!["requirement-twice"]);
    }

    #[test]
    fn a_delta_makes_a_new_spec_from_its_purpose_and_what_it_adds() {
        let delta = delta_of("## Purpose\n\nStates what a gear does.\n\n## ADDED Requirements\n\n### Requirement: A gear turns\n\nT.\n\n#### Scenario: S\n\n- x\n").0;
        let (spec, findings) = applied("gears", None, &delta);
        assert_eq!(findings, Vec::new());
        assert_eq!(
            printed(&spec.unwrap()),
            "# gears\n\n## Purpose\n\nStates what a gear does.\n\n## Requirements\n\n### Requirement: A gear turns\n\nT.\n\n#### Scenario: S\n\n- x\n"
        );
    }

    #[test]
    fn a_delta_that_makes_a_spec_without_a_purpose_is_refused() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: A gear turns\n\nT.\n\n#### Scenario: S\n\n- x\n").0;
        let (spec, findings) = applied("gears", None, &delta);
        assert!(spec.is_none());
        assert_eq!(kinds(&findings), vec!["purpose-missing"]);
    }

    #[test]
    fn a_purpose_in_a_delta_takes_the_place_of_the_purpose_of_the_main_spec() {
        let delta = delta_of("## Purpose\n\nStates more.\n").0;
        let (spec, _) = applied("widgets", Some(&main()), &delta);
        assert_eq!(
            printed(&spec.unwrap()),
            MAIN.replace("States what a widget does.", "States more.")
        );
    }
}
