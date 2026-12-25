# Give a unit a new base

## Why

`spec-units apply` refuses a unit when a requirement that its delta modifies, removes or renames differs between the main spec and the commit in the file `base` of the unit. When a work branch takes in its base branch, by a rebase or by a merge, and that branch changed such a requirement, the delta is written again on the new text. `apply` still refuses, because `base` names the old commit, and no command gives a unit a new one.

From 2026-12-14 to 2026-12-25, 28 pieces of work in repositories that use the tool met this. The way that was taken by hand is to move the unit aside or remove it, to run `spec-units start` again and to restore the files. It has two faults:

- `base` then names a commit of the work branch. The next rebase rewrites that commit, so the same steps are taken again, and a fresh clone of the pull request does not hold the commit from before.
- The files of the unit leave their place for a moment. Once the files of another unit came back in their stead and were committed.

## What Changes

- A new command, `spec-units rebase [<name>] --onto <commit>`, writes a new commit into the `base` of an open unit and changes no other file. It refuses a revision that names no commit, a commit that is not reachable from `HEAD`, and a commit that holds the folder of the unit.
- The refusal of `apply` for a requirement that changed names the way on: write the delta again, then run the new command.
- The model of the life of a unit gets the step, and the replay does it with the binary.
- The readme and the skill say when the command is run.
- The output with `--json` gets the fields of the new command, so its version becomes 3.

What stays out:

- Writing the delta again. The command does not read the deltas, and does not tell whether they were written again.
- `apply` still refuses a requirement that changed after the commit in `base`.
- The refusal of `apply` for a commit in `base` that the repository does not hold keeps its text.

## Impact

- New spec: `rebase`. Changed specs: `apply`, `output`, `unit-life`, `skill`, `repository`.
- Files of this repository: `src/rebase.rs` (new), `src/lib.rs`, `src/main.rs`, `src/git.rs`, `src/apply.rs`, `src/output.rs`, `models/unit-life.qnt`, `tests/commands/`, `tests/fields/version-3.txt` (new), `tests/model.rs`, `tests/repository.rs`, `README.md` and `skills/spec-units/SKILL.md`.
- A program that takes version 2 of the output alone refuses the output of this version until it takes 3. `scripts/spec-units.ts` of Home is one. The fields of `start`, `check` and `apply` stay as they are.
- A repository that uses the tool gets the command when it takes this version.
