# Settle the findings of a unit

## Why

While a unit is built, the work meets things that the unit was not started for: a requirement that the code breaks, a check that can be made only after the merge, a behavior that no requirement asks for yet. A repository that the tool keeps has no place for them. Each is written into a list outside the repository, one line a sighting, and the unit is filed.

In the list of works of Home, read on 2026-12-31, 286 works are held by no session, and about 15 are added a day since 2026-12-12. Read once by one reader and sorted by hand, 93 of them say a fault, 48 a check that waits for a merge, and 145 a thing that nobody asked for or an answer that a person owes. Two faults of the tool let this through:

- A unit is filed while a requirement that it changes is known to be broken. The fault leaves the unit and becomes a work of nobody.
- A cause that is seen twice is written twice. 57 of the lines say that a test fails at times, and the reading found four causes in them.

The rule that mends both is one that the tool keeps for specs already: a spec holds each requirement name once, and what is known of a requirement is written at that requirement.

## What Changes

- A finding is a file `findings/<spec>/<requirement>.md`. Its place is its requirement, so one requirement has one finding, and a later sighting is one more line of that file.
- Each sighting is of one of two kinds. `broken`: the code does not do what the requirement says. `waiting`: nothing can be settled now, because the check needs the merge, because the spec does not hold the requirement yet, or because a person owes an answer. A requirement is broken as long as its finding holds one sighting of the kind `broken`.
- A new command, `spec-units find <spec> <requirement> --kind <kind> --seen <text>`, writes the finding, or adds the sighting to the one that is there. It needs no open unit.
- `spec-units apply` refuses a unit whose delta modifies, removes or renames a requirement that has a finding of the kind `broken`. The unit settles the finding: its branch mends the fault and takes out the sightings of the kind `broken`, and the file goes when no sighting is left.
- `spec-units check` refuses a finding that names no requirement of a main spec and is not `waiting`, a finding with no sighting, and a `broken` finding that the branch removed since the commit in `base` while no delta of the unit names its requirement.
- `spec-units check` says in its last line, and in its JSON, how many requirements are broken and how many wait. A count is no problem and changes no exit code.
- A `waiting` finding is removed in any branch, by the unit that adds its requirement or with the line of what was seen.
- The model of the life of a unit gets the three steps and the two rules, and the replay does them with the binary.
- The readme and the skill say where a finding goes, and that a thing met during a unit is written as a finding and not into a list outside the repository.
- The output with `--json` gets the fields of the new command and the two counts of `check`, so its version becomes 4.

What stays out:

- The tool reads what is written. A fault that nobody wrote as a finding is not refused, and neither is a session that writes it into a list outside the repository.
- Whether a finding is true. The tool does not run the code.
- Lines that such a list holds already. They are sorted by their cause and written as findings by hand.
- The work that a `waiting` finding asks for. It is built when a unit is started for it.

## Verified

`models/unit-life.qnt` holds the two rules beside the four that it had, each with a switch.

| Model | Runs | Every state, with TLC |
| --- | --- | --- |
| As built, the six rules on | 16 pass | 240,385 distinct states, depth 23, no violation |
| A unit is applied over a broken finding of its requirement | 1 passes, the invariant is broken | a violation is found |
| A second sighting adds a finding | 1 passes, the invariant is broken | a violation is found |
| Each of the four older rules left out | 1 passes each | not run again |

The model has two units, two requirements and one requirement a unit. It shows that the rules are enough when they are kept, and not that a session writes each fault down.

## Impact

- New spec: `findings`. Changed specs: `apply`, `check`, `layout`, `output`, `unit-life`, `skill`, `repository`.
- Files of this repository: `src/find.rs` (new), `src/finding.rs` (new), `src/apply.rs`, `src/check.rs`, `src/git.rs`, `src/lib.rs`, `src/output.rs`, `src/plan.rs`, `src/text.rs`, `src/main.rs`, `models/unit-life.qnt`, `tests/commands/`, `tests/fields/version-4.txt` (new), `tests/model.rs`, `tests/repository.rs`, `README.md` and `skills/spec-units/SKILL.md`.
- A repository that takes this version holds no finding, so no unit that is open there is refused by the new rule on that day.
- The last line of `check` gets another form, so a program that compares it whole needs the new one.
- A program that takes version 3 of the output alone refuses the output of this version until it takes 4. `scripts/spec-units.ts` of Home is one.
- A finding that is met while no unit is open is written in a branch of its own, which costs more than a line in a list outside the repository.