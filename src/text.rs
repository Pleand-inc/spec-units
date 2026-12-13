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

struct Line<'a> {
    number: usize,
    text: &'a str,
    heading: Option<(usize, &'a str)>,
}

fn lines_of(text: &str) -> Vec<Line<'_>> {
    let mut fence: Option<&str> = None;
    let mut lines = Vec::new();
    for (index, text) in text.lines().enumerate() {
        let trimmed = text.trim_start();
        let mark = if trimmed.starts_with("```") {
            Some("```")
        } else if trimmed.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        let mut heading = None;
        match (fence, mark) {
            (None, Some(mark)) => fence = Some(mark),
            (Some(open), Some(mark)) if open == mark => fence = None,
            (None, None) => heading = heading_of(text),
            _ => {}
        }
        lines.push(Line {
            number: index + 1,
            text,
            heading,
        });
    }
    lines
}

fn heading_of(line: &str) -> Option<(usize, &str)> {
    let level = line
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &line[level..];
    if !rest.starts_with(' ') {
        return None;
    }
    Some((level, rest.trim()))
}

fn name_after<'a>(title: &'a str, label: &str) -> Option<&'a str> {
    title.strip_prefix(label).map(str::trim)
}

fn block_of(lines: &[Line<'_>]) -> String {
    let mut first = 0;
    let mut last = lines.len();
    while first < last && lines[first].text.trim().is_empty() {
        first += 1;
    }
    while last > first && lines[last - 1].text.trim().is_empty() {
        last -= 1;
    }
    lines[first..last]
        .iter()
        .map(|line| line.text.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

impl Requirement {
    pub fn text(&self) -> String {
        let lines = lines_of(&self.body);
        let end = lines
            .iter()
            .position(|line| is_scenario(line))
            .unwrap_or(lines.len());
        block_of(&lines[..end])
    }

    pub fn scenarios(&self) -> Vec<Scenario> {
        let lines = lines_of(&self.body);
        let starts: Vec<usize> = (0..lines.len())
            .filter(|index| is_scenario(&lines[*index]))
            .collect();
        let mut scenarios = Vec::new();
        for (place, start) in starts.iter().enumerate() {
            let end = starts.get(place + 1).copied().unwrap_or(lines.len());
            let (_, title) = lines[*start].heading.unwrap_or((4, ""));
            scenarios.push(Scenario {
                name: name_after(title, SCENARIO).unwrap_or("").to_string(),
                text: block_of(&lines[start + 1..end]),
                line: self.body_line + lines[*start].number - 1,
            });
        }
        scenarios
    }
}

fn is_scenario(line: &Line<'_>) -> bool {
    matches!(line.heading, Some((4, title)) if name_after(title, SCENARIO).is_some())
}

fn is_requirement(line: &Line<'_>) -> bool {
    matches!(line.heading, Some((3, title)) if name_after(title, REQUIREMENT).is_some())
}

fn ends_a_section(line: &Line<'_>) -> bool {
    matches!(line.heading, Some((level, _)) if level <= 2)
}

fn requirements_of(lines: &[Line<'_>], faults: &mut Vec<Fault>) -> Vec<Requirement> {
    let starts: Vec<usize> = (0..lines.len())
        .filter(|index| is_requirement(&lines[*index]))
        .collect();
    let before = starts.first().copied().unwrap_or(lines.len());
    if let Some(line) = lines[..before]
        .iter()
        .find(|line| !line.text.trim().is_empty())
    {
        faults.push(Fault {
            line: line.number,
            message: "text stands before the first requirement of the section".to_string(),
        });
    }
    let mut requirements = Vec::new();
    for (place, start) in starts.iter().enumerate() {
        let end = starts.get(place + 1).copied().unwrap_or(lines.len());
        let (_, title) = lines[*start].heading.unwrap_or((3, ""));
        let name = name_after(title, REQUIREMENT).unwrap_or("").to_string();
        if name.is_empty() {
            faults.push(Fault {
                line: lines[*start].number,
                message: "a requirement has no name".to_string(),
            });
        }
        let body_line = lines[start + 1..end]
            .iter()
            .find(|line| !line.text.trim().is_empty())
            .map(|line| line.number)
            .unwrap_or(lines[*start].number + 1);
        requirements.push(Requirement {
            name,
            body: block_of(&lines[start + 1..end]),
            line: lines[*start].number,
            body_line,
        });
    }
    requirements
}

fn joined(lines: &[Line<'_>]) -> String {
    lines
        .iter()
        .map(|line| line.text)
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn spec_of(text: &str) -> (Spec, Vec<Fault>) {
    let lines = lines_of(text);
    let mut faults = Vec::new();
    let start = lines
        .iter()
        .position(|line| line.heading == Some((2, "Requirements")));
    let Some(start) = start else {
        faults.push(Fault {
            line: 1,
            message: "the spec has no section Requirements".to_string(),
        });
        let spec = Spec {
            head: joined(&lines).trim_end().to_string(),
            requirements: Vec::new(),
            tail: String::new(),
        };
        if purpose_in(&spec.head).is_none() {
            faults.push(Fault {
                line: 1,
                message: "the spec has no Purpose".to_string(),
            });
        }
        return (spec, faults);
    };
    let end = lines[start + 1..]
        .iter()
        .position(ends_a_section)
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());
    let head = joined(&lines[..start]).trim_end().to_string();
    if purpose_in(&head).is_none() {
        faults.push(Fault {
            line: 1,
            message: "the spec has no Purpose".to_string(),
        });
    }
    let requirements = requirements_of(&lines[start + 1..end], &mut faults);
    let tail = joined(&lines[end..]).trim_end().to_string();
    (
        Spec {
            head,
            requirements,
            tail,
        },
        faults,
    )
}

fn purpose_span(lines: &[Line<'_>]) -> Option<(usize, usize)> {
    let start = lines
        .iter()
        .position(|line| line.heading == Some((2, "Purpose")))?;
    let end = lines[start + 1..]
        .iter()
        .position(ends_a_section)
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());
    Some((start, end))
}

pub fn purpose_in(head: &str) -> Option<String> {
    let lines = lines_of(head);
    let (start, end) = purpose_span(&lines)?;
    let purpose = block_of(&lines[start + 1..end]);
    if purpose.is_empty() {
        None
    } else {
        Some(purpose)
    }
}

pub fn head_with_purpose(head: &str, purpose: &str) -> String {
    let lines = lines_of(head);
    let Some((start, end)) = purpose_span(&lines) else {
        let kept = head.trim_end();
        return format!("{kept}\n\n## Purpose\n\n{purpose}");
    };
    let mut parts = vec![joined(&lines[..=start]), String::new(), purpose.to_string()];
    if end < lines.len() {
        parts.push(String::new());
        parts.push(joined(&lines[end..]).trim_end().to_string());
    }
    parts.join("\n")
}

pub fn head_of_a_new_spec(capability: &str, purpose: &str) -> String {
    format!("# {capability}\n\n## Purpose\n\n{purpose}")
}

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

pub fn delta_of(text: &str) -> (Delta, Vec<Fault>) {
    let lines = lines_of(text);
    let mut faults = Vec::new();
    let mut delta = Delta::default();
    let starts: Vec<usize> = (0..lines.len())
        .filter(|index| matches!(lines[*index].heading, Some((2, _))))
        .collect();
    let before = starts.first().copied().unwrap_or(lines.len());
    for line in &lines[..before] {
        let is_title = matches!(line.heading, Some((1, _)));
        if !is_title && !line.text.trim().is_empty() {
            faults.push(Fault {
                line: line.number,
                message: "text stands before the first section of the delta".to_string(),
            });
            break;
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    for (place, start) in starts.iter().enumerate() {
        let end = starts.get(place + 1).copied().unwrap_or(lines.len());
        let (_, title) = lines[*start].heading.unwrap_or((2, ""));
        let body = &lines[start + 1..end];
        if seen.contains(&title) {
            faults.push(Fault {
                line: lines[*start].number,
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
                        line: lines[*start].number,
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
                line: lines[*start].number,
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

fn renames_of(lines: &[Line<'_>], faults: &mut Vec<Fault>) -> Vec<Rename> {
    let mut renames = Vec::new();
    let mut from: Option<(String, usize)> = None;
    for line in lines {
        let text = line.text.trim();
        if text.is_empty() {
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
