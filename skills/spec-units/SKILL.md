---
name: spec-units
description: Work on a repository whose specs are kept with spec-units. Use it to propose a unit of work, build it, verify it, or change it after a review.
---

# spec-units

A unit is the work of one branch. It lives in `units/open/<name>/` and holds a proposal, a design and one spec delta or more. The main specs live in `specs/<name>/spec.md`.

The folder of a unit is made by `spec-units start <name>`, and in no other way. The command writes the commit that the unit begins at into the file `base` of the folder.

`spec-units check` says what a unit lacks and where a delta does not fit the main spec. `spec-units apply` writes the deltas into the main specs and files the unit under `units/filed/`. Its commit is the last one of the branch before the merge.

When the work branch took in its base branch, by a rebase or by a merge, and a requirement that a delta modifies, removes or renames changed there, write the delta again on the new text of the main spec, and then run `spec-units rebase --onto <commit>`, which writes the commit into `base`. The commit is one of the base branch that holds the new text, and not one of the work branch.

A session takes 12 steps in four stages. It takes the stage that the work is at.

## Propose

1. Load the context of the repository: its rules, the main specs that the work touches, and the code they describe.
2. Run `spec-units start <name>` on the work branch, then write the proposal, the design and the spec delta, and then review the scenarios of the delta. Run `spec-units check` until it ends with 0.

## Apply

3. Read the unit: its proposal, its design and each spec delta.
4. Build to its specs. Each scenario of a delta gets a test, and the code is written until each test passes.

## Verify

5. Load the unit and the work of the branch.
6. Check that every requirement of each delta is met by the work.
7. Check that every scenario of each delta holds, by its test or by running it.
8. Check that the work follows the design. Where it does not, change the work or the design, and say which.

## Update

9. Read the unit as it stands.
10. Understand the change asked for, and what it changes in the proposal, the design and the deltas.
11. Reconcile the change with the unit: say which files change, and in which order.
12. Change one file at a time, and run `spec-units check` after each.

## Files

A spec starts with a title, a section `## Purpose` and a section `## Requirements`. A requirement is a heading `### Requirement: <name>` with its text and one scenario or more. A scenario is a heading `#### Scenario: <name>` with its lines.

A delta holds the sections it needs of `## ADDED Requirements`, `## MODIFIED Requirements`, `## REMOVED Requirements` and `## RENAMED Requirements`. A modified requirement is written whole. A rename is a pair of lines, `- FROM:` and `- TO:`, each with the heading of the requirement between backticks. A delta that makes a new spec starts with a section `## Purpose`.

The design holds what the review of the scenarios found, in a section `## Scenario review`. The review reads each requirement of the delta and looks for a clause that no scenario shows, and for a behavior that every scenario of the requirement lets through. When the review was made, and not before, the section gets the line `Ended: 2026-12-17T09:09:41Z`, with the time in UTC at which it ended. A requirement that is added or changed after that, for a reason outside the review, is reviewed again, and the section gets one more line `Ended:`.

A unit holds no `tasks.md` and no list of boxes to tick. The steps of the work are the scenarios of its deltas.
