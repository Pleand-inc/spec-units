use apply_core::{added, modified, position, removed, renamed, Entry};

use crate::text::{head_of_a_new_spec, head_with_purpose, Delta, Rename, Requirement, Spec};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Misfit {
    pub kind: &'static str,
    pub requirement: Option<String>,
    pub line: Option<usize>,
    pub message: String,
}

#[derive(Default)]
struct Texts(Vec<String>);

impl Texts {
    fn id_of(&mut self, text: &str) -> usize {
        if let Some(id) = self.0.iter().position(|known| known == text) {
            return id;
        }
        self.id_of_a_new(text)
    }

    fn id_of_a_new(&mut self, text: &str) -> usize {
        self.0.push(text.to_string());
        self.0.len() - 1
    }

    fn text_of(&self, id: usize) -> String {
        self.0.get(id).cloned().unwrap_or_default()
    }
}

fn missing(name: &str, line: usize, act: &str) -> Misfit {
    Misfit {
        kind: "requirement-missing",
        requirement: Some(name.to_string()),
        line: Some(line),
        message: format!(
            "the delta {act} the requirement \"{name}\", which the main spec does not hold"
        ),
    }
}

fn exists(name: &str, line: usize, act: &str) -> Misfit {
    Misfit {
        kind: "requirement-exists",
        requirement: Some(name.to_string()),
        line: Some(line),
        message: format!(
            "the delta {act} the requirement \"{name}\", which the main spec already holds"
        ),
    }
}

fn without_scenario(requirement: &Requirement) -> Option<Misfit> {
    if requirement.scenarios().is_empty() {
        Some(Misfit {
            kind: "requirement-without-scenario",
            requirement: Some(requirement.name.clone()),
            line: Some(requirement.line),
            message: format!(
                "the requirement \"{}\" of the delta has no scenario",
                requirement.name
            ),
        })
    } else {
        None
    }
}

fn modified_twice(requirement: &Requirement) -> Misfit {
    Misfit {
        kind: "requirement-twice",
        requirement: Some(requirement.name.clone()),
        line: Some(requirement.line),
        message: format!(
            "the delta modifies the requirement \"{}\" twice",
            requirement.name
        ),
    }
}

#[derive(Default)]
struct Plan {
    names: Texts,
    bodies: Texts,
    entries: Vec<Entry>,
    modified: Vec<usize>,
    misfits: Vec<Misfit>,
}

impl Plan {
    fn of(main: Option<&Spec>) -> Plan {
        let mut plan = Plan::default();
        for requirement in main.iter().flat_map(|main| &main.requirements) {
            let entry = Entry {
                name: plan.names.id_of(&requirement.name),
                body: plan.bodies.id_of_a_new(&requirement.body),
            };
            plan.entries.push(entry);
        }
        plan
    }

    fn rename(&mut self, rename: &Rename) {
        let from = self.names.id_of(&rename.from);
        let to = self.names.id_of(&rename.to);
        if position(&self.entries, from).is_none() {
            self.misfits
                .push(missing(&rename.from, rename.line, "renames"));
        } else if position(&self.entries, to).is_some() {
            self.misfits
                .push(exists(&rename.to, rename.line, "renames another to"));
        } else {
            self.entries = renamed(&self.entries, from, to);
        }
    }

    fn remove(&mut self, requirement: &Requirement) {
        let name = self.names.id_of(&requirement.name);
        if position(&self.entries, name).is_none() {
            self.misfits
                .push(missing(&requirement.name, requirement.line, "removes"));
        } else {
            self.entries = removed(&self.entries, name);
        }
    }

    fn modify(&mut self, requirement: &Requirement) {
        let name = self.names.id_of(&requirement.name);
        self.misfits.extend(without_scenario(requirement));
        if self.modified.contains(&name) {
            self.misfits.push(modified_twice(requirement));
        } else if position(&self.entries, name).is_none() {
            self.misfits
                .push(missing(&requirement.name, requirement.line, "modifies"));
        } else {
            self.modified.push(name);
            let body = self.bodies.id_of_a_new(&requirement.body);
            self.entries = modified(&self.entries, name, body);
        }
    }

    fn add(&mut self, requirement: &Requirement) {
        let name = self.names.id_of(&requirement.name);
        self.misfits.extend(without_scenario(requirement));
        if position(&self.entries, name).is_some() {
            self.misfits
                .push(exists(&requirement.name, requirement.line, "adds"));
        } else {
            let body = self.bodies.id_of_a_new(&requirement.body);
            self.entries = added(&self.entries, Entry { name, body });
        }
    }

    fn requirements(&self) -> Vec<Requirement> {
        self.entries
            .iter()
            .map(|entry| Requirement {
                name: self.names.text_of(entry.name),
                body: self.bodies.text_of(entry.body),
                line: 0,
                body_line: 0,
            })
            .collect()
    }
}

#[must_use]
pub fn applied(
    capability: &str,
    main: Option<&Spec>,
    delta: &Delta,
) -> (Option<Spec>, Vec<Misfit>) {
    let mut plan = Plan::of(main);
    for rename in &delta.renamed {
        plan.rename(rename);
    }
    for requirement in &delta.removed {
        plan.remove(requirement);
    }
    for requirement in &delta.modified {
        plan.modify(requirement);
    }
    for requirement in &delta.added {
        plan.add(requirement);
    }

    let head = match (main, &delta.purpose) {
        (Some(main), Some(purpose)) => head_with_purpose(&main.head, purpose),
        (Some(main), None) => main.head.clone(),
        (None, Some(purpose)) => head_of_a_new_spec(capability, purpose),
        (None, None) => {
            plan.misfits.push(Misfit {
                kind: "purpose-missing",
                requirement: None,
                line: None,
                message: format!("the delta makes the spec {capability} and gives it no Purpose"),
            });
            String::new()
        }
    };

    if !plan.misfits.is_empty() {
        return (None, plan.misfits);
    }

    let spec = Spec {
        head,
        requirements: plan.requirements(),
        tail: main.map_or_default(|main| main.tail.clone()),
    };
    (Some(spec), plan.misfits)
}

#[must_use]
pub fn touched_by(delta: &Delta) -> Vec<&str> {
    let is_given_by_a_rename = |name: &str| delta.renamed.iter().any(|rename| rename.to == name);
    delta
        .renamed
        .iter()
        .map(|rename| rename.from.as_str())
        .chain(
            delta
                .removed
                .iter()
                .map(|requirement| requirement.name.as_str()),
        )
        .chain(
            delta
                .modified
                .iter()
                .map(|requirement| requirement.name.as_str())
                .filter(|name| !is_given_by_a_rename(name)),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{delta_of, printed, spec_of};

    const MAIN: &str = "# widgets\n\n## Purpose\n\nStates what a widget does.\n\n## Requirements\n\n### Requirement: A widget turns\n\nA widget turns.\n\n#### Scenario: A push\n\n- **WHEN** pushed\n- **THEN** it turns\n\n### Requirement: A widget stops\n\nA widget stops.\n\n#### Scenario: A hold\n\n- **WHEN** held\n- **THEN** it stops\n\n### Requirement: A widget hums\n\nA widget hums.\n\n#### Scenario: A hum\n\n- **WHEN** on\n- **THEN** it hums\n";

    fn main() -> Spec {
        spec_of(MAIN).0
    }

    fn kinds(misfits: &[Misfit]) -> Vec<&'static str> {
        misfits.iter().map(|misfit| misfit.kind).collect()
    }

    #[test]
    fn a_delta_renames_removes_modifies_and_adds_in_that_order() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: A widget glows\n\nA widget glows.\n\n#### Scenario: A glow\n\n- **WHEN** dark\n- **THEN** it glows\n\n## MODIFIED Requirements\n\n### Requirement: A widget spins\n\nA widget spins fast.\n\n#### Scenario: A push\n\n- **WHEN** pushed\n- **THEN** it spins fast\n\n## REMOVED Requirements\n\n### Requirement: A widget stops\n\n## RENAMED Requirements\n\n- FROM: `### Requirement: A widget turns`\n- TO: `### Requirement: A widget spins`\n").0;
        let (spec, misfits) = applied("widgets", Some(&main()), &delta);
        assert_eq!(misfits, Vec::new());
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
        let (spec, misfits) = applied("widgets", Some(&main()), &delta);
        assert!(spec.is_none());
        assert_eq!(
            kinds(&misfits),
            vec![
                "requirement-missing",
                "requirement-missing",
                "requirement-missing"
            ]
        );
        let named: Vec<&str> = misfits
            .iter()
            .map(|misfit| misfit.requirement.as_deref().unwrap())
            .collect();
        assert_eq!(named, vec!["Absent three", "Absent two", "Absent one"]);
    }

    #[test]
    fn a_delta_that_adds_a_requirement_the_main_spec_holds_is_refused() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: A widget hums\n\nT.\n\n#### Scenario: S\n\n- x\n").0;
        let (spec, misfits) = applied("widgets", Some(&main()), &delta);
        assert!(spec.is_none());
        assert_eq!(kinds(&misfits), vec!["requirement-exists"]);
        assert_eq!(misfits[0].requirement.as_deref(), Some("A widget hums"));
    }

    #[test]
    fn a_rename_to_a_name_in_use_is_refused() {
        let delta =
            delta_of("## RENAMED Requirements\n\n- FROM: A widget turns\n- TO: A widget hums\n").0;
        let (_, misfits) = applied("widgets", Some(&main()), &delta);
        assert_eq!(kinds(&misfits), vec!["requirement-exists"]);
    }

    #[test]
    fn a_requirement_of_a_delta_without_a_scenario_is_refused() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: Bare new\n\nT.\n\n## MODIFIED Requirements\n\n### Requirement: A widget hums\n\nT.\n").0;
        let (_, misfits) = applied("widgets", Some(&main()), &delta);
        assert_eq!(
            kinds(&misfits),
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
        let (_, misfits) = applied("widgets", Some(&main()), &delta);
        assert_eq!(kinds(&misfits), vec!["requirement-twice"]);
    }

    #[test]
    fn a_delta_makes_a_new_spec_from_its_purpose_and_what_it_adds() {
        let delta = delta_of("## Purpose\n\nStates what a gear does.\n\n## ADDED Requirements\n\n### Requirement: A gear turns\n\nT.\n\n#### Scenario: S\n\n- x\n").0;
        let (spec, misfits) = applied("gears", None, &delta);
        assert_eq!(misfits, Vec::new());
        assert_eq!(
            printed(&spec.unwrap()),
            "# gears\n\n## Purpose\n\nStates what a gear does.\n\n## Requirements\n\n### Requirement: A gear turns\n\nT.\n\n#### Scenario: S\n\n- x\n"
        );
    }

    #[test]
    fn a_delta_that_makes_a_spec_without_a_purpose_is_refused() {
        let delta = delta_of("## ADDED Requirements\n\n### Requirement: A gear turns\n\nT.\n\n#### Scenario: S\n\n- x\n").0;
        let (spec, misfits) = applied("gears", None, &delta);
        assert!(spec.is_none());
        assert_eq!(kinds(&misfits), vec!["purpose-missing"]);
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
