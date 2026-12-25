# Design

## Context

See proposal.md for the motivation. What was read, at `origin/develop` c87c036:

- `change_of` of `src/apply.rs` reads the main spec at the commit in `base` and adds one problem of the kind `requirement-changed` for each requirement that differs. `start` of `src/start.rs` is the one place that writes `base`, and it writes `HEAD`.
- `finish` of `src/main.rs` prints each problem as one line on the error stream, or the one object with `--json`. No other line goes to the error stream of a refusal.
- `tests/commands/json.rs` gathers the fields of every command and compares them with the file of the version, `tests/fields/version-2.txt`.
- The model holds no commits. It holds `changed`, the open units whose requirement changed after they began.

What was seen in two trials, each in a clone of a repository that uses the tool, with a delta that was left on the old text: with the old `base`, `apply` refused the delta. With a new `base` that was written by hand, `apply` ended with 0 and took the change of the base branch out of the main spec.

## Decisions

### A command writes a new base, and the session names the commit

`spec-units rebase [<name>] --onto <commit>` writes the full hash of `<commit>` into `base` and changes no other file. It prints the unit, the commit before and the commit now.

- Reason: the unit stays in its place, and `base` can name a commit of the base branch. Such a commit stands through each later rebase and merge, and a fresh clone of the pull request holds it.
- Rejected: starting the unit again, which is what is done by hand. It moves the files of the unit, and `base` names a commit of the work branch.
- Rejected: no stored `base`, with the beginning read from the history when `apply` runs. After a rebase the history gives the new beginning by itself, so a delta that was left on the old text would overwrite the change of the base branch with no refusal. That is what `apply` guards against.
- Rejected: the command without `--onto`, taking `HEAD`. `HEAD` is a commit of the work branch.
- Cost: the command is a claim of the session that each delta was written again on the text at that commit. The tool does not check the claim.

### Three kinds of commit are refused

| Refused | Kind of the problem | Reason |
| --- | --- | --- |
| a revision that resolves to no commit | `commit-unknown` | there is nothing to write |
| a commit that is not reachable from `HEAD` | `commit-not-on-the-branch` | the branch did not take its text in, and a clone of the branch need not hold it |
| a commit that holds `units/open/<name>/` | `commit-holds-the-unit` | it is a commit of the work of the branch, which a later rebase rewrites |

- Each refusal has a kind of its own, and the `unit` of the object is then null. Reason: a program that reads the JSON tells the three apart without reading the message. The kinds are written as those of `src/check.rs` and `src/start.rs` are, such as `base-unknown` and `branch-holds-a-unit`. Rejected: one kind for all three.
- Each problem has the path of the file `base` of the unit. When a commit is both not reachable and holds the folder, such as one from before a rebase, both problems are reported, as `start` reports each of its own.
- `git rev-parse --verify` answers `^HEAD` with a hash that has `^` before it and ends with 0. The answer is taken only when it is a full hash, which `base_of` of `src/check.rs` tells.
- `git merge-base --is-ancestor` tells whether the commit is reachable. The folder is looked for at the commit with the path from the folder of the run, as `file_at` of `src/git.rs` reads a file, so a repository that keeps its specs in a folder below the root of git is read too.

### A commit of the work branch from before the unit was committed is taken

`rebase` takes a commit of the work branch that does not hold the folder of the unit, and prints no problem.

- Reason: the tool does not know the base branch, and cannot tell such a commit from one of the base branch.
- Rejected: an argument that names the base branch. Each call would have to carry it, and the tool has no other use for it.

### Two `--onto` in one call are a wrong call

- Reason: `base` holds one commit, and a command that takes one of the two drops the other without a word.
- Rejected: taking the last one, as `arguments_of` of `src/main.rs` does with two `--date`.

### The unit is found by its folder, and nothing else of it is read

- `rebase` takes a name, or the one open unit, by the rule of `apply` and with its kinds of problem: `no-open-unit`, `several-open-units` and `no-such-unit`. The rule is written once and used by both. The message for several units says "the one to apply" today and gets a wording that fits both commands.
- `rebase` does not run `check`. Reason: a unit gets its new base in the middle of its work, when `check` may fail it, and `apply` runs `check` before it writes.
- A `base` that is missing or holds no full hash is written like any other, and the commit before is then null in JSON. Reason: a merge that left the marks of a conflict in `base` is mended by the same act, and no fourth refusal is needed.
- `base` is written as `apply` writes a file, to a new file that takes the place of the old one. When the write fails, `base` is as it was and the problem is of the kind `unwritable`.

### The way on stands in the message of each problem

The message of `requirement-changed` goes on after the commit: `write the delta again on the text of the main spec, then run`, the command `spec-units rebase <unit> --onto <commit>` with the name of the unit in the place of `<unit>`, and `with a commit of the base branch that holds that text`.

- Reason: the spec `output` gives the error stream one line for each problem, and the JSON a `message` for each. The message is on both, so both outputs name the way on with no new field, as the message of `lacks-review` names the form that is missing.
- The command in the message names the unit. Reason: with several units open, `rebase` refuses a call without a name, so the command without it could not be run as the message gives it.
- Rejected: one line after the problems. It is no problem and has no path, so it breaks the form of the error stream, and the JSON would need a field of its own.
- Rejected: a line on the standard output. That stream says what the command did, and here it did nothing.
- Cost: a unit with many changed requirements prints the sentence once for each.

### The version of the JSON becomes 3

- Reason: the file of a version holds every field of every command, and `rebase` brings fields of its own. A version that is held does not change, so the fields are held in `tests/fields/version-3.txt`, and the file of version 2 stays as it is.
- The unit of `rebase` holds `name`, `path`, `before` and `base`, and is null when the command refused, as that of `start` is.
- Cost: a program that takes version 2 alone has to take 3 before it reads this version, though no field that it reads changed.

### The model gets the step and no fifth broken model

- The step `rebase` takes the unit out of `changed`, and is refused for a name that no open unit has. `drift` puts every open unit into `changed`, as before. The replay runs `spec-units rebase <name> --onto HEAD`: it commits no open unit, so `HEAD` there holds no folder of one, and it is the last commit that changed the main spec.
- No model with this rule broken is added. Reason: each broken model reaches a state that breaks the invariant. A rebase that leaves the unit in `changed` makes the model refuse more, and no state breaks a rule. A rebase after which a later change is not seen ends in an apply of a changed unit, which is what `changedApplied` holds already.
- What shows a binary whose `rebase` does nothing: the replay, where the model takes an apply after a rebase and the binary refuses it. The test therefore asks that the traces hold such an apply.
- The three refusals of a commit are not in the model, since it holds no commits. The tests of the command show them.
- A copy of the model with the step was run before the build, with quint 0.35.0 and the seed of the replay. Its runs passed, and the search of every state found none that breaks the invariant. The 40 traces hold 179 rebases refused and 95 taken, 2 applies taken after the rebase of a changed unit, and 3 applies refused for a change after a rebase. No replay with a binary was run.

### The readme and the skill say when it is run

- The readme gets the command in its list and one paragraph after the one on `apply`.
- The skill gets two sentences after the paragraph on `check` and `apply`, and its twelve steps stay. Reason: the occasion can come at any stage, whenever the branch takes in its base branch.

## Risks / Trade-offs

- A session gives a unit a new `base` before it wrote the delta again. `apply` then writes the older text over the change of the base branch with no refusal. The readme, the skill and the message of `apply` each name the delta first.
- A commit of the work branch from before the folder of the unit was committed holds no such folder, and `rebase` takes it. So does it take the commit that filed the unit, when the filing was reverted later. The messages and the texts ask for a commit of the base branch.
- When the open unit itself was merged into the base branch, each later commit of that branch holds its folder, and `rebase` refuses it. A unit is the work of one branch, so this is left as it is.
- In a shallow clone git does not see the commits that were cut off, and `rebase` refuses them.

## Scenario review

One run searched 13 requirements with 34 scenarios, and returned 55 clauses, 16 clauses that were not shown, 4 with no scenario and 12 in part, and 7 behaviors. Its verdicts rest on a reading.

Ended: 2026-12-25T07:20:32Z

Cut:

- Nothing was cut. Each of the five requirements of `rebase` states one behavior: what the command writes, which commits it refuses, how it takes its unit, that it does not judge the unit, and how it is called.
- The two scenarios `The commit of the beginning is not there` and `The base holds no commit` stay apart: the output names the commit before in the first and says that there was none in the second.
- The two scenarios of "Rebase does not judge the unit" stay apart: the first shows the claim that the tool does not check, the second a unit that `check` fails.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "From then on `apply` compares the requirements of the unit with those at the new commit", shown in part | | "A requirement changed again after the rebase" |
| `rebase` takes a commit of the work branch from before the folder of the unit was committed, without a word | None: the requirement now allows it, "`rebase` takes a commit of the work branch from before the folder of the unit was committed", and the design holds the decision | "A commit of the work branch from before the unit was committed" shows it |
| "With one unit open, `rebase` takes that unit and needs no name"; "changes no file" when no unit is open | | "One unit is open and none is named"; "No unit is open" names the files |
| `rebase` prints a line on a delta that is no problem | "what it prints is the unit and the two commits, and nothing of a delta" | "The delta was left on the old text" |
| "A word that begins with a hyphen is no commit", for a word with one hyphen | | "Rebase is called wrongly" names `--onto -x` |
| `rebase` takes the last of two `--onto` | "with two `--onto`" among the wrong calls | "Rebase is called wrongly" names the call |
| The refusals of a commit have one kind, or the object holds no `unit` | "The kind of its problem is `commit-unknown` for the first, `commit-not-on-the-branch` for the second and `commit-holds-the-unit` for the third, and with `--json` the `unit` of the object is null" | "The refusals in JSON" |
| The way on for a requirement that the delta removes or renames; "that holds that text" | | "A removed and a renamed requirement changed"; "Two requirements changed" and "The refusal in JSON" name the text |
| The message of `apply` gives the command without the name of the unit, and `rebase` refuses it when several units are open | "`spec-units rebase <unit> --onto <commit>`, with the name of the unit in the place of `<unit>`" | "Two requirements changed", "A removed and a renamed requirement changed" and "The refusal in JSON" |
| The refusal for a commit in `base` that the repository does not hold names `spec-units rebase` | "the message says that alone and names no way on" | "The commit in the base is not in the repository" |
| `start`, `check` or `apply` prints a field that version 2 did not have | "The fields that `start`, `check` and `apply` print are those of version 2" | "The fields of the other commands" |
| "Each problem holds its `kind`, `path`, `line`, `message`, and the `unit`, `spec` and `requirement` it is about" | | "The fields of a problem" |
| "`check` adds every spec", for a main spec with its fields | | "The specs in the object of check" |
| "or null for a document that the unit lacks", for the proposal | | "A unit without a proposal" |
| "`start` adds the unit it made" | | "A start in JSON" |
| "`apply` adds the folder it filed the unit in and what it changed in each spec" | | "An apply in JSON" |
| "for each version of the JSON, a file with every field and the kind of its value" | | "The files of the versions" |
| "A change to a field of a version that is held fails the tests until the version is raised and a new file is added" | | "A field is added, taken out or gets another kind"; "The version is raised without a file" |
| The steps of the model to write a file of a unit, to switch the branch and to check | | "The runs write, check and switch" |
| "The invariant of the model holds these four rules" | | "The invariant is broken with one rule left out" |
| "a requirement that a delta modifies, removes or renames changed there", in the skill | | "The skill is read for the new base" names the three |

Asked:

- none

Dropped:

- "`check` adds every spec", for a second main spec in the object, and "as it read them", for the texts of a spec: a clause of the main spec as it stood, which this unit does not change and for which the repository holds no test; it is left.
- "or null for a document that ... is not text", for the proposal: a clause of the main spec as it stood, which this unit does not change and for which the repository holds no test; it is left.
- "to write or erase a file of a unit", for the step that erases: a clause of the main spec as it stood, which this unit does not change and for which the repository holds no test; it is left.

Not searched:

- `rebase`, "Rebase writes the commit that a unit begins at": the scenario "A requirement changed again after the rebase".
- `rebase`, "Rebase refuses a commit that a unit cannot begin at": the sentence on the kinds and the null `unit`, the sentence on a commit from before the folder was committed, and the scenarios "The refusals in JSON" and "A commit of the work branch from before the unit was committed".
- `rebase`, "Rebase takes its unit as apply does": the scenario "One unit is open and none is named", and the words on the files in "No unit is open".
- `rebase`, "Rebase does not judge the unit": the sentence on what the command prints, and the last line of "The delta was left on the old text".
- `rebase`, "Rebase takes one commit and one name at most": the words on two `--onto`, and the two calls added to "Rebase is called wrongly".
- `apply`, "The refusal of a changed requirement names the way on": the name of the unit in the sentence on the command, the sentence on a commit that the repository does not hold, the scenarios "A removed and a renamed requirement changed" and "The commit in the base is not in the repository", and the words changed in "Two requirements changed" and "The refusal in JSON".
- `output`, "With --json a command prints one object": the sentence on the fields of version 2, and the scenarios "The fields of the other commands", "The fields of a problem", "The specs in the object of check", "A unit without a proposal", "A start in JSON" and "An apply in JSON".
- `output`, "The fields of each version are held": the scenarios "A field is added, taken out or gets another kind", "The version is raised without a file" and "The files of the versions".
- `unit-life`, "A model states the life of a unit": the scenarios "The runs write, check and switch" and "The invariant is broken with one rule left out".
- `skill`, "The skill says when a unit gets a new base": the words "modifies, removes or renames" in "The skill is read for the new base".
