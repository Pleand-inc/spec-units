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

- Reason: one form can be compared, and the other script that reads the line takes both. A line such as `Ended: not read` says that the time is missing, and a later line with a time mends it.
- The form alone is read, as `--date` of `apply` reads a day: `2026-02-30` passes both.
- Rejected: any text after `Ended:`. A line that was left to be filled would pass.

### One kind of problem, `lacks-review`, for a missing section and a missing time

- Reason: the same act mends both, and the message names the heading and the line.
- A unit without a design gets `lacks-design` alone, and `start` goes on to name the proposal, the design and the delta as what a new unit lacks: the review is a part of the design.

### No setting turns it off

- Reason: the tool has no file of settings, and a repository that forgot the review would forget the setting.

## Risks

- The work branches that are open when a repository takes this version fail there until their unit is reviewed.
