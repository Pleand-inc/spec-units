# Design

## Context

See proposal.md for the motivation. What was read, at `origin/develop` 8b0a879:

- `read_unit` of `src/check.rs` reads the proposal, the design, the base, the boxes to tick and the deltas of a unit, and adds one `Problem` for each lack. `apply` runs `check` and refuses when it finds a problem.
- `src/text.rs` tells a heading from a line inside a fenced block for specs and deltas.
- `src/day.rs` reads a day for the option `--date` of `apply`.
- The 25 units with a delta that a repository with this tool filed on 2026-12-16 and 2026-12-17: 9 hold the section, 8 of them with a line `Ended:`, each in the form `2026-12-17T02:21:26Z`.
- A trial on three of its units whose faults were known: a search of the scenarios named the fault in four of six runs. A review finds a part of what is missing and not all of it.

The check is code: one more reading of a text that `check` already holds. It touches no screen and no data that is kept.

## Decisions

### The check stands in `check` of the tool

- Reason: each repository with the tool runs `check` on its pull requests, whoever opened them and wherever, and `apply` files nothing that `check` fails. The sessions that left the review out were long ones, in which the step of a skill was lost when the conversation was summarized.
- Rejected: a hook on the machine of a session at the opening of a pull request. A pull request that is opened without the hook passes.
- Rejected: the skill alone, as today.
- Cost: every repository with the tool gets the fault with its next version.

### The section and the time are read, and not the findings

- Reason: the time is the one line that says that the review came to an end, and the units that were reviewed hold it already. What a good review holds differs with the unit, and a check of its tables would ask for a form and not for a review.
- Cost: a heading and a time that were written without a review pass. The skill says when the line is written.

### The line takes a time in UTC, with or without the seconds

- Reason: one form can be compared, and `scripts/review-of-the-unit.ts` of Home, which compares the time with that of a kept run, takes both. A line such as `Ended: not read` says that the time is missing, and a later line with a time mends it.
- The form alone is read, as `--date` of `apply` reads a day: `2026-02-30` passes both.
- Rejected: any text after `Ended:`. A line that was left to be filled would pass.

### A fenced block ends where Markdown ends it

- Reason: the reader of the lines cut each fence to three marks and let any line with the same mark close it, so a review that stood inside a block of four marks passed, and one that followed such a block failed. A block ends at a line that holds its mark alone, as many times as the line that opened it or more, and a line that holds a code span such as ```` ```start``` ```` opens none.
- The reader is one for the designs, the specs and the deltas, so the specs and the deltas are read this way too.
- A heading is what the reader took for one before: marks at the start of a line and a space after them. A heading that is indented, that has a tab after its marks or that is underlined ends no section.

### One kind of problem, `lacks-review`, for a missing section and a missing time

- Reason: the same act mends both, and the message names the heading and the line.
- A unit without a design gets `lacks-design` alone, and `start` goes on to name the proposal, the design and the delta as what a new unit lacks: the review is a part of the design.

### No setting turns it off

- Reason: the tool has no file of settings, and a repository that forgot the review would forget the setting.

## Risks

- The work branches that are open when a repository takes this version fail there until their unit is reviewed.
- A delta that changes after its review keeps the old line, and `check` passes it. The skill says that such a requirement is reviewed again, and nothing checks it.

## The checks of the built change

- `cargo test --workspace` on macOS passed but for ten tests of `tests/proof.rs`, whose tool found no toolchain on that machine: `cannot inspect …/anneal-rustc-capture`. The change leaves `apply-core` as it was, and the check of a pull request runs those tests.
- `cargo mutants --in-diff`, on the lines of `src` that the change writes, made 39 mutants: 35 were caught and 4 did not compile. It ran the tests of the library and those of the commands without the replay of the model.
- The version before this change and this one printed the same `check --json` for this repository and for two others, which hold their specs and their units with the tool. In the same folders no spec holds a block of four marks.
- A review of the change by a reader who had not built it found the reading of a block of four marks, and two scenarios whose tied test passed with the behavior broken. Those two tests were completed.

## Scenario review

3 requirements and 11 scenarios were searched. The run returned 26 clauses, 11 of them not shown in full or in part, and 3 behaviors. It read the files and ran nothing.

Ended: 2026-12-17T11:15:26Z

Cut:

- check, reworded: the sentence on the time asked for a day and a time of day that exist. It asks for the form alone, as `--date` of `apply` does, and "A review that did not end" names `Ended: <time>` in place of two times that do not exist.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "Check reads the specs and the open units ...": each main spec, each open unit, one line for each problem with its path, the last line with the counts, and the end with 1 | | "A spec and two units with a problem each" |
| A heading inside a fenced block does not count | | "The form shown in a fenced block" with the heading in the block and the line after it; "A heading in a fenced block of the review" |
| `check` reports a filed unit without a review | The requirement now says "the design of an open unit" | "A filed unit without a review" |
| The problem has another kind than `lacks-review` | "with a problem of the kind `lacks-review`" | "A design without the section" names the kind |
| A time of the right form that is no time, which the run named beside its count | "`check` reads the form alone" | "A review that ended" passes `Ended: 2026-02-30T25:61:00Z` |
| The skill: the review comes after the delta and before the building; what was found stands in the section; the time is in UTC and that of the end | | "Step 2 is read for the review"; "The section on the files is read for the review" |
| The skill says that a delta that changed after its review needs no new one | A requirement that is added or changed after that, for a reason outside the review, is reviewed again | "The section on the files is read for the review" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the sentences that the table names, and "A fenced block that holds the marks of a shorter one", which shows the clause on a fenced block and was written after the review of the built change.
