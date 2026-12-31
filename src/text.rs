use crate::day::is_a_time;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub name: String,
    pub text: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub name: String,
    pub body: String,
    pub line: usize,
    pub body_line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub line: usize,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spec {
    pub head: String,
    pub requirements: Vec<Requirement>,
    pub tail: String,
}

impl Spec {
    #[must_use]
    pub fn holds(&self, requirement: &str) -> bool {
        self.requirements
            .iter()
            .any(|held| held.name == requirement)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rename {
    pub from: String,
    pub to: String,
    pub line: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub purpose: Option<String>,
    pub added: Vec<Requirement>,
    pub modified: Vec<Requirement>,
    pub removed: Vec<Requirement>,
    pub renamed: Vec<Rename>,
}

const REQUIREMENT: &str = "Requirement:";
const SCENARIO: &str = "Scenario:";

struct Heading {
    level: usize,
    title: String,
}

struct Line {
    number: usize,
    text: String,
    heading: Option<Heading>,
    fenced: bool,
}

impl Line {
    fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    fn title_at(&self, level: usize) -> Option<&str> {
        self.heading
            .as_ref()
            .filter(|heading| heading.level == level)
            .map(|heading| heading.title.as_str())
    }
}

struct Fence {
    mark: char,
    length: usize,
}

impl Fence {
    fn is_closed_by(&self, line: &str) -> bool {
        let text = line.trim();
        text.len() >= self.length && text.chars().all(|mark| mark == self.mark)
    }
}

fn fence_opened_by(line: &str) -> Option<Fence> {
    let text = line.trim_start();
    let mark = text
        .chars()
        .next()
        .filter(|mark| matches!(mark, '`' | '~'))?;
    let after = text.trim_start_matches(mark);
    let length = text.len() - after.len();
    let is_code_in_a_line = mark == '`' && after.contains('`');
    (length >= 3 && !is_code_in_a_line).then_some(Fence { mark, length })
}

fn lines_of(text: &str) -> Vec<Line> {
    let mut fence: Option<Fence> = None;
    let mut lines = Vec::new();
    for (index, text) in text.lines().enumerate() {
        let fenced = fence.is_some();
        lines.push(Line {
            number: index + 1,
            text: text.to_string(),
            heading: if fenced { None } else { heading_of(text) },
            fenced,
        });
        fence = match fence {
            Some(open) if open.is_closed_by(text) => None,
            Some(open) => Some(open),
            None => fence_opened_by(text),
        };
    }
    lines
}

fn heading_of(line: &str) -> Option<Heading> {
    let rest = line.trim_start_matches('#');
    let level = line.len() - rest.len();
    if level == 0 || level > 6 || !rest.starts_with(' ') {
        return None;
    }
    Some(Heading {
        level,
        title: rest.trim().to_string(),
    })
}

fn block_of(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|line| line.text.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
        .trim_matches('\n')
        .to_string()
}

fn cut_at(lines: &[Line], opens: fn(&Line) -> bool) -> (&[Line], &[Line]) {
    lines
        .iter()
        .position(opens)
        .and_then(|place| lines.split_at_checked(place))
        .unwrap_or((lines, &[]))
}

fn sections_of(lines: &[Line], opens: fn(&Line) -> bool) -> Vec<(&Line, &[Line])> {
    let (_, mut rest) = cut_at(lines, opens);
    let mut sections = Vec::new();
    while let Some((opening, after)) = rest.split_first() {
        let (body, next) = cut_at(after, opens);
        sections.push((opening, body));
        rest = next;
    }
    sections
}

impl Requirement {
    #[must_use]
    pub fn text(&self) -> String {
        let lines = lines_of(&self.body);
        let (before, _) = cut_at(&lines, is_scenario);
        block_of(before)
    }

    #[must_use]
    pub fn scenarios(&self) -> Vec<Scenario> {
        let lines = lines_of(&self.body);
        sections_of(&lines, is_scenario)
            .into_iter()
            .map(|(opening, body)| Scenario {
                name: scenario_named_by(opening).unwrap_or_default().to_string(),
                text: block_of(body),
                line: self.body_line + opening.number - 1,
            })
            .collect()
    }
}

fn scenario_named_by(line: &Line) -> Option<&str> {
    line.title_at(4)?.strip_prefix(SCENARIO).map(str::trim)
}

fn requirement_named_by(line: &Line) -> Option<&str> {
    line.title_at(3)?.strip_prefix(REQUIREMENT).map(str::trim)
}

fn is_scenario(line: &Line) -> bool {
    scenario_named_by(line).is_some()
}

fn is_requirement(line: &Line) -> bool {
    requirement_named_by(line).is_some()
}

fn opens_a_section(line: &Line) -> bool {
    line.title_at(2).is_some()
}

fn ends_a_section(line: &Line) -> bool {
    line.heading
        .as_ref()
        .is_some_and(|heading| heading.level <= 2)
}

fn opens_the_requirements(line: &Line) -> bool {
    line.title_at(2) == Some("Requirements")
}

fn opens_the_purpose(line: &Line) -> bool {
    line.title_at(2) == Some("Purpose")
}

fn opens_the_review(line: &Line) -> bool {
    line.title_at(2) == Some("Scenario review")
}

fn says_when_the_review_ended(line: &Line) -> bool {
    !line.fenced && line.text.strip_prefix("Ended: ").is_some_and(is_a_time)
}

#[must_use]
pub fn holds_a_review_that_ended(design: &str) -> bool {
    sections_of(&lines_of(design), ends_a_section)
        .into_iter()
        .any(|(opening, body)| {
            opens_the_review(opening) && body.iter().any(says_when_the_review_ended)
        })
}

fn requirements_of(lines: &[Line], faults: &mut Vec<Fault>) -> Vec<Requirement> {
    let (before, _) = cut_at(lines, is_requirement);
    if let Some(line) = before.iter().find(|line| !line.is_blank()) {
        faults.push(Fault {
            line: line.number,
            message: "text stands before the first requirement of the section".to_string(),
        });
    }
    let mut requirements = Vec::new();
    for (opening, body) in sections_of(lines, is_requirement) {
        let name = requirement_named_by(opening)
            .unwrap_or_default()
            .to_string();
        if name.is_empty() {
            faults.push(Fault {
                line: opening.number,
                message: "a requirement has no name".to_string(),
            });
        }
        let body_line = body
            .iter()
            .find(|line| !line.is_blank())
            .map_or(opening.number + 1, |line| line.number);
        requirements.push(Requirement {
            name,
            body: block_of(body),
            line: opening.number,
            body_line,
        });
    }
    requirements
}

fn joined(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|line| line.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn no_purpose() -> Fault {
    Fault {
        line: 1,
        message: "the spec has no Purpose".to_string(),
    }
}

#[must_use]
pub fn spec_of(text: &str) -> (Spec, Vec<Fault>) {
    let lines = lines_of(text);
    let mut faults = Vec::new();
    let (head, from_the_requirements) = cut_at(&lines, opens_the_requirements);
    let head = joined(head).trim_end().to_string();
    let Some((_, after)) = from_the_requirements.split_first() else {
        faults.push(Fault {
            line: 1,
            message: "the spec has no section Requirements".to_string(),
        });
        if purpose_in(&head).is_none() {
            faults.push(no_purpose());
        }
        let spec = Spec {
            head,
            requirements: Vec::new(),
            tail: String::new(),
        };
        return (spec, faults);
    };
    if purpose_in(&head).is_none() {
        faults.push(no_purpose());
    }
    let (section, tail) = cut_at(after, ends_a_section);
    let requirements = requirements_of(section, &mut faults);
    let tail = joined(tail).trim_end().to_string();
    (
        Spec {
            head,
            requirements,
            tail,
        },
        faults,
    )
}

#[must_use]
pub fn purpose_in(head: &str) -> Option<String> {
    let lines = lines_of(head);
    let (_, from_the_purpose) = cut_at(&lines, opens_the_purpose);
    let (_, after) = from_the_purpose.split_first()?;
    let (section, _) = cut_at(after, ends_a_section);
    let purpose = block_of(section);
    if purpose.is_empty() {
        None
    } else {
        Some(purpose)
    }
}

#[must_use]
pub fn head_with_purpose(head: &str, purpose: &str) -> String {
    let lines = lines_of(head);
    let (before, from_the_purpose) = cut_at(&lines, opens_the_purpose);
    let Some((opening, after)) = from_the_purpose.split_first() else {
        let kept = head.trim_end();
        return format!("{kept}\n\n## Purpose\n\n{purpose}");
    };
    let (_, rest) = cut_at(after, ends_a_section);
    let kept = joined(rest);
    let mut parts: Vec<&str> = before.iter().map(|line| line.text.as_str()).collect();
    parts.extend([opening.text.as_str(), "", purpose]);
    if !rest.is_empty() {
        parts.extend(["", kept.trim_end()]);
    }
    parts.join("\n")
}

#[must_use]
pub fn head_of_a_new_spec(capability: &str, purpose: &str) -> String {
    format!("# {capability}\n\n## Purpose\n\n{purpose}")
}

#[must_use]
pub fn printed(spec: &Spec) -> String {
    let mut out = String::new();
    out.push_str(spec.head.trim_end());
    out.push_str("\n\n## Requirements\n");
    for requirement in &spec.requirements {
        out.push_str("\n### Requirement: ");
        out.push_str(&requirement.name);
        out.push('\n');
        if !requirement.body.is_empty() {
            out.push('\n');
            out.push_str(&requirement.body);
            out.push('\n');
        }
    }
    if !spec.tail.is_empty() {
        out.push('\n');
        out.push_str(&spec.tail);
        out.push('\n');
    }
    out
}

const ADDED: &str = "ADDED Requirements";
const MODIFIED: &str = "MODIFIED Requirements";
const REMOVED: &str = "REMOVED Requirements";
const RENAMED: &str = "RENAMED Requirements";

#[must_use]
pub fn delta_of(text: &str) -> (Delta, Vec<Fault>) {
    let lines = lines_of(text);
    let mut faults = Vec::new();
    let mut delta = Delta::default();
    let (before, _) = cut_at(&lines, opens_a_section);
    let loose = before
        .iter()
        .find(|line| line.title_at(1).is_none() && !line.is_blank());
    if let Some(line) = loose {
        faults.push(Fault {
            line: line.number,
            message: "text stands before the first section of the delta".to_string(),
        });
    }
    let mut seen: Vec<&str> = Vec::new();
    for (opening, body) in sections_of(&lines, opens_a_section) {
        let title = opening.title_at(2).unwrap_or_default();
        if seen.contains(&title) {
            faults.push(Fault {
                line: opening.number,
                message: format!("the delta holds the section {title} twice"),
            });
            continue;
        }
        seen.push(title);
        match title {
            "Purpose" => {
                let purpose = block_of(body);
                if purpose.is_empty() {
                    faults.push(Fault {
                        line: opening.number,
                        message: "the Purpose of the delta is empty".to_string(),
                    });
                } else {
                    delta.purpose = Some(purpose);
                }
            }
            ADDED => delta.added = requirements_of(body, &mut faults),
            MODIFIED => delta.modified = requirements_of(body, &mut faults),
            REMOVED => delta.removed = requirements_of(body, &mut faults),
            RENAMED => delta.renamed = renames_of(body, &mut faults),
            other => faults.push(Fault {
                line: opening.number,
                message: format!("the delta holds a section it does not know: {other}"),
            }),
        }
    }
    let holds_nothing = delta.purpose.is_none()
        && delta.added.is_empty()
        && delta.modified.is_empty()
        && delta.removed.is_empty()
        && delta.renamed.is_empty();
    if holds_nothing && faults.is_empty() {
        faults.push(Fault {
            line: 1,
            message: "the delta holds no change".to_string(),
        });
    }
    (delta, faults)
}

fn renames_of(lines: &[Line], faults: &mut Vec<Fault>) -> Vec<Rename> {
    let mut renames = Vec::new();
    let mut from: Option<(String, usize)> = None;
    for line in lines {
        let text = line.text.trim();
        if line.is_blank() {
            continue;
        }
        if let Some(name) = renamed_name(text, "- FROM:") {
            if from.is_some() {
                faults.push(Fault {
                    line: line.number,
                    message: "a FROM of a rename has no TO".to_string(),
                });
            }
            from = Some((name, line.number));
        } else if let Some(name) = renamed_name(text, "- TO:") {
            match from.take() {
                Some((from, number)) => renames.push(Rename {
                    from,
                    to: name,
                    line: number,
                }),
                None => faults.push(Fault {
                    line: line.number,
                    message: "a TO of a rename has no FROM".to_string(),
                }),
            }
        } else {
            faults.push(Fault {
                line: line.number,
                message: "a line of the renames is neither a FROM nor a TO".to_string(),
            });
        }
    }
    if let Some((_, number)) = from {
        faults.push(Fault {
            line: number,
            message: "a FROM of a rename has no TO".to_string(),
        });
    }
    renames
}

fn renamed_name(line: &str, label: &str) -> Option<String> {
    let rest = line.strip_prefix(label)?.trim();
    let rest = match rest
        .strip_prefix('`')
        .and_then(|rest| rest.strip_suffix('`'))
    {
        Some(inner) if inner.trim_start().starts_with('#') => inner,
        _ => rest,
    };
    let rest = rest.trim().trim_start_matches('#').trim();
    let name = rest.strip_prefix(REQUIREMENT).unwrap_or(rest).trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "# widgets\n\n## Purpose\n\nStates what a widget does.\n\n## Requirements\n\n### Requirement: A widget turns\n\nA widget turns when it is pushed.\n\n#### Scenario: A push\n\n- **WHEN** a widget is pushed\n- **THEN** it turns\n\n#### Scenario: No push\n\n- **WHEN** nothing pushes a widget\n- **THEN** it stays\n\n### Requirement: A widget stops\n\nA widget stops when it is held.\n\n#### Scenario: A hold\n\n- **WHEN** a widget is held\n- **THEN** it stops\n";

    #[test]
    fn a_spec_gives_its_purpose_its_requirements_and_their_scenarios() {
        let (spec, faults) = spec_of(SPEC);
        assert_eq!(faults, Vec::new());
        assert_eq!(
            purpose_in(&spec.head),
            Some("States what a widget does.".to_string())
        );
        assert_eq!(spec.requirements.len(), 2);
        let first = &spec.requirements[0];
        assert_eq!(first.name, "A widget turns");
        assert_eq!(first.line, 9);
        assert_eq!(first.text(), "A widget turns when it is pushed.");
        let scenarios = first.scenarios();
        assert_eq!(scenarios.len(), 2);
        assert_eq!(scenarios[0].name, "A push");
        assert_eq!(scenarios[0].line, 13);
        assert_eq!(
            scenarios[0].text,
            "- **WHEN** a widget is pushed\n- **THEN** it turns"
        );
        assert_eq!(scenarios[1].name, "No push");
        assert_eq!(scenarios[1].line, 18);
    }

    #[test]
    fn a_spec_that_is_printed_reads_as_it_was_written() {
        let (spec, _) = spec_of(SPEC);
        assert_eq!(printed(&spec), SPEC);
    }

    #[test]
    fn a_spec_keeps_what_stands_after_its_requirements() {
        let text = format!("{SPEC}\n## Notes\n\nA note.\n");
        let (spec, faults) = spec_of(&text);
        assert_eq!(faults, Vec::new());
        assert_eq!(spec.requirements.len(), 2);
        assert_eq!(spec.tail, "## Notes\n\nA note.");
        assert_eq!(printed(&spec), text);
    }

    #[test]
    fn a_spec_without_requirements_or_without_a_purpose_has_a_fault() {
        let (_, faults) = spec_of("# widgets\n\n## Purpose\n\nStates it.\n");
        assert_eq!(faults[0].message, "the spec has no section Requirements");
        let (_, faults) = spec_of("# widgets\n\n## Requirements\n");
        assert_eq!(faults[0].message, "the spec has no Purpose");
        let (_, faults) = spec_of("# widgets\n\n## Purpose\n\n## Requirements\n");
        assert_eq!(faults[0].message, "the spec has no Purpose");
    }

    #[test]
    fn a_heading_inside_a_fence_is_not_a_heading() {
        let text = "# w\n\n## Purpose\n\nP.\n\n## Requirements\n\n### Requirement: One\n\nText.\n\n```\n### Requirement: Not one\n#### Scenario: Not one\n```\n\n#### Scenario: One\n\n- **WHEN** a\n- **THEN** b\n";
        let (spec, faults) = spec_of(text);
        assert_eq!(faults, Vec::new());
        assert_eq!(spec.requirements.len(), 1);
        assert_eq!(spec.requirements[0].scenarios().len(), 1);
    }

    fn levels_of(text: &str) -> Vec<Option<usize>> {
        lines_of(text)
            .iter()
            .map(|line| line.heading.as_ref().map(|heading| heading.level))
            .collect()
    }

    #[test]
    fn a_heading_is_one_to_six_marks_and_then_a_space() {
        assert_eq!(
            levels_of("# one\n###### six\n####### seven\n#mark\n indented\n"),
            [Some(1), Some(6), None, None, None]
        );
    }

    #[test]
    fn a_fence_is_closed_by_the_mark_that_opened_it_alone() {
        assert_eq!(
            levels_of("```\n~~~\n# inside\n```\n# outside\n"),
            [None, None, None, None, Some(1)]
        );
    }

    #[test]
    fn a_fence_is_closed_by_its_mark_alone_on_a_line_and_as_long_as_it_was_opened() {
        for (text, levels) in [
            (
                "````\n```\n# inside\n````\n# outside\n",
                [None, None, None, None, Some(1)],
            ),
            (
                "```\n```js\n# inside\n  ````  \n# outside\n",
                [None, None, None, None, Some(1)],
            ),
            (
                "~~~ `a`\n# inside\n~~~\n# one\n# two\n",
                [None, None, None, Some(1), Some(1)],
            ),
        ] {
            assert_eq!(levels_of(text), levels, "{text}");
        }
    }

    #[test]
    fn a_line_with_code_between_backticks_opens_no_fence() {
        assert_eq!(
            levels_of("```start``` runs it\n# one\n``\n# two\n"),
            [None, Some(1), None, Some(1)]
        );
    }

    #[test]
    fn a_requirement_without_a_body_has_its_body_on_the_line_after_its_heading() {
        let text = "# w\n\n## Purpose\n\nP.\n\n## Requirements\n\n### Requirement: One\n";
        let (spec, _) = spec_of(text);
        let lines: Vec<(usize, usize)> = spec
            .requirements
            .iter()
            .map(|requirement| (requirement.line, requirement.body_line))
            .collect();
        assert_eq!(lines, [(9, 10)]);
    }

    #[test]
    fn text_before_the_first_requirement_is_a_fault() {
        let text =
            "# w\n\n## Purpose\n\nP.\n\n## Requirements\n\nLoose text.\n\n### Requirement: One\n";
        let (_, faults) = spec_of(text);
        assert_eq!(faults.len(), 1);
        assert_eq!(faults[0].line, 9);
    }

    #[test]
    fn the_purpose_of_a_head_is_replaced_and_the_rest_is_kept() {
        let head = "# widgets\n\n## Purpose\n\nOld.\n\n## Glossary\n\nA word.";
        assert_eq!(
            head_with_purpose(head, "New."),
            "# widgets\n\n## Purpose\n\nNew.\n\n## Glossary\n\nA word."
        );
        assert_eq!(
            head_with_purpose("# widgets\n\n## Purpose\n\nOld.", "New."),
            "# widgets\n\n## Purpose\n\nNew."
        );
    }

    #[test]
    fn a_delta_gives_its_four_lists_and_its_purpose() {
        let text = "# Spec Delta\n\n## Purpose\n\nStates it.\n\n## ADDED Requirements\n\n### Requirement: New\n\nText.\n\n#### Scenario: S\n\n- **WHEN** a\n- **THEN** b\n\n## MODIFIED Requirements\n\n### Requirement: Changed\n\nText.\n\n#### Scenario: S\n\n- **WHEN** a\n- **THEN** b\n\n## REMOVED Requirements\n\n### Requirement: Gone\n\nReason: not needed.\n\n## RENAMED Requirements\n\n- FROM: `### Requirement: The flow `x` starts`\n- TO: `### Requirement: The flow `x` starts and ends`\n- FROM: Plain old\n- TO: Plain new\n";
        let (delta, faults) = delta_of(text);
        assert_eq!(faults, Vec::new());
        assert_eq!(delta.purpose, Some("States it.".to_string()));
        assert_eq!(delta.added[0].name, "New");
        assert_eq!(delta.modified[0].name, "Changed");
        assert_eq!(delta.removed[0].name, "Gone");
        assert_eq!(delta.removed[0].body, "Reason: not needed.");
        assert_eq!(delta.renamed[0].from, "The flow `x` starts");
        assert_eq!(delta.renamed[0].to, "The flow `x` starts and ends");
        assert_eq!(delta.renamed[1].from, "Plain old");
        assert_eq!(delta.renamed[1].to, "Plain new");
    }

    #[test]
    fn a_delta_with_a_section_it_does_not_know_has_a_fault() {
        let (_, faults) = delta_of("## ADDED Requirement\n\n### Requirement: New\n");
        assert_eq!(
            faults[0].message,
            "the delta holds a section it does not know: ADDED Requirement"
        );
    }

    #[test]
    fn a_delta_with_a_section_twice_or_with_no_change_has_a_fault() {
        let (_, faults) = delta_of(
            "## ADDED Requirements\n\n### Requirement: A\n\n## ADDED Requirements\n\n### Requirement: B\n",
        );
        assert_eq!(
            faults[0].message,
            "the delta holds the section ADDED Requirements twice"
        );
        let (_, faults) = delta_of("# Spec Delta\n");
        assert_eq!(faults[0].message, "the delta holds no change");
        let (_, faults) = delta_of("");
        assert_eq!(faults[0].message, "the delta holds no change");
    }

    #[test]
    fn a_rename_without_its_pair_has_a_fault() {
        let (_, faults) = delta_of(
            "## RENAMED Requirements\n\n- FROM: A\n- FROM: B\n- TO: C\n- TO: D\nloose\n- FROM: E\n",
        );
        let messages: Vec<&str> = faults.iter().map(|fault| fault.message.as_str()).collect();
        assert_eq!(
            messages,
            vec![
                "a FROM of a rename has no TO",
                "a TO of a rename has no FROM",
                "a line of the renames is neither a FROM nor a TO",
                "a FROM of a rename has no TO",
            ]
        );
    }
}
