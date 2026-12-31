# Design

## Context

See proposal.md for the motivation. What was read, at `origin/develop` 1f1c53a:

- `check` of `src/check.rs` reads the main specs and the open units from the disk and calls no git. `apply` runs it first and refuses when it finds a problem, so what `check` fails stops each unit.
- `change_of` of `src/apply.rs` lists the requirements that a delta modifies, removes or renames with `touched_by`, and compares each with the commit in `base`. A renamed requirement is listed under its old name.
- `RealDisk` of `src/apply.rs` writes a file by putting a new one in its place, and `undo` puts back files and folders.
- `today` of `src/day.rs` gives the day of the run, and `fits_as_a_name` of `src/start.rs` tells a name that a folder can carry.
- `src/plan.rs` has a type `Finding`, which is a fault of a delta.
- In the model a requirement can be broken and waiting at once: the run `secondSightingAddsNoFindingTest` finds one requirement broken, then waiting, and expects both.

The names of the requirements of five repositories with specs of this form were read, 11,771 of them: the longest has 166 bytes, and names hold backticks, slashes, colons, angle brackets, quotes and Korean letters.

## Decisions

### Each sighting carries its kind

A finding is one file, and each of its sightings is `broken` or `waiting`. A requirement is broken as long as one sighting of that kind is left. To settle a finding is to take out its sightings of the kind `broken`, and the file goes when no sighting is left.

- Reason: a requirement that is broken and whose repair also waits for a merge has one finding, as the model has it. Settling one kind leaves the other.
- Rejected: one kind for the file. The second sighting of another kind then changes the kind of the first one, or is refused and has no place.
- Rejected: one file for each kind. One requirement then has two findings.

### A finding is a title and one line for each sighting

```markdown
# The tool greets by name

- broken 2026-12-30: Ada is greeted as ADA
- waiting 2026-12-31: the greeting in the log of the release
```

- The title holds the exact name. Reason: the name of the file does not give it back.
- The day is that of the run, as the day of a filed unit is. Reason: a sighting that comes again on another day is another sighting, and the history of a squashed branch does not keep the day.
- Any other line that is not empty is a fault. Reason: a line such as `- Broken: x` that was passed over would let its unit through. The marks of a conflict, which two branches leave that see one requirement, are found in the same way.
- Rejected: a section for each kind. A sighting is then no longer one line at the end of the file.
- Cost: a finding holds no longer text. What needs more is a unit.

### The name of the file is the name of the requirement with hyphens

Lower case, each run of characters that are neither letters nor digits as one hyphen, none at the ends. Letters are those of any script, as `char::is_alphanumeric` tells them.

- Reason: a requirement name holds `/`, which no file name can hold, and backticks, colons and brackets, which a shell or Windows reads in another way. The longest name that was read gives 169 bytes with `.md`, under the 240 that `find` can write on a disk that takes names of 255.
- Lower case: on a disk that takes `A.md` and `a.md` as one file, two names that differ in case alone would share a file there and not elsewhere.
- Two names can give one place. In the five repositories no two requirements of one spec do. `find` refuses the second name, because the title tells the two apart. It also refuses a `waiting` sighting whose name gives the place of a requirement that the main spec holds under another name, because the finding would take that place from it.
- Rejected: the exact name with its marks written as codes. A name of Korean letters or with backticks could not be read in a list of files.
- Rejected: a number or a hash. The place would not say its requirement.

### The kinds of the problems

| Command | Kind | Path and line | `unit` | `spec` and `requirement` |
| --- | --- | --- | --- | --- |
| `check`, `find` | `finding-unreadable` | the finding, the line of the fault, or null when it is not text | null | the folder; the title, or null when none was read |
| `check` | `finding-without-sighting` | the finding, line 1 | null | both |
| `check` | `requirement-missing` | the finding, its first `broken` sighting | null | both |
| `check` | `finding-removed` | the place of the finding, null | the unit | both |
| `apply` | `requirement-broken` | the finding, its first `broken` sighting | the unit | both |
| `find` | `requirement-missing` | the place of the finding, null | null | both, as given |
| `find` | `name-unfit` | `findings`, null | null | both, as given |
| `find` | `name-in-use` | the place of the finding, line 1, or null when no file is there | null | both, as given |
| `find` | `unwritable` | the place of the finding, null | null | both, as given |
| `find` | `spec-unreadable`, `unreadable` | the main spec, the line of the fault, or null when it is not text | null | the spec; null |

- `requirement-missing`, `name-unfit`, `name-in-use`, `unwritable`, `spec-unreadable` and `unreadable` are kinds that the tool has. Reason: they say the same fact there.
- `apply` names the finding and not the delta. Reason: the finding is the file that is opened next, and its line says what is broken.
- `finding-removed` and `requirement-broken` carry the way on in the message, as `requirement-changed` does.
- `check` does not name a broken requirement that the unit touches. Reason: a unit in the middle of its repair passes `check`, and `apply` is the point at which it is left behind. In the model `check` reads no finding either.

### A removal is compared with the commit in `base`

`check` lists the files under `findings/` at that commit with `git ls-tree -r -z --name-only <base> -- findings/`, reads each with `file_at`, and compares the broken requirements there with those on the disk.

- `-z` gives a name of another script as it is. The path is relative to the folder of the run, so specs in a folder below the root of git are read too.
- A finding whose sighting was given the kind `waiting` by hand counts as removed. Reason: the fault is then no longer refused by `apply`.
- A delta of any open unit counts. Reason: with two units open, the finding that one settled would otherwise stop the other, and with it both.
- A finding that the base branch settled and the branch took in looks the same as one that the branch removed. After a rebase of the branch no commit tells the two apart, so the way on is `spec-units rebase`, as it is for a changed requirement.
- When the repository does not hold the commit, nothing is compared. Reason: a shallow clone runs `check` too, and today it passes there. `apply` refuses such a unit with `base-unknown`.
- Rejected: comparing where no unit is open. There is no commit to compare with, and the tool does not know the base branch.

### A repair changes its requirement in a delta

The unit that mends a fault modifies the requirement. The tool takes a modified requirement whose text is the same, and the skill asks for the scenario that shows the fault.

- Reason: the fault passed every scenario of the requirement, or its test was missing. The delta is also what `check` and `apply` read.

### `find` asks for no unit, no branch and no git

- Reason: a fault is met on any branch, and in the model a find is taken in every state.
- It reads the one main spec that it names, when that is there, and no other. When that spec cannot be read, both kinds are refused with its faults. Reason: `requirement-missing` would name the wrong fault, and a waiting finding could take the place of a requirement that was not read.
- The name of the spec has to fit as that of a unit, by `fits_as_a_name`. Each folder of `specs/` in the five repositories fits.
- The finding is written with `RealDisk`, and folders that were made are removed when it fails, with `undo`.
- The kind, the text and the count of the options are read with the other arguments, so a wrong one ends with 2, as a wrong `--date` does. A text that begins with two hyphens is refused, because `--seen --json` would take the option as the text.

### The code

- `src/finding.rs` holds the place, the reading and the printing of a finding, and `src/find.rs` the command. `check`, `apply` and `find` use the one reader.
- The type `Finding` of `src/plan.rs` gets the name `Misfit`. Reason: a finding is now the file, and one word for two things misleads the reader of `check`.
- `touched_by` moves to where `check` and `apply` both reach it.

### The version of the JSON becomes 4

- `find` prints `finding` with `spec`, `requirement`, `path`, `created` and `sightings`, or null when it refused. `created` and a count are how `apply` tells of a spec.
- The kind, the day and the text are not printed. Reason: the caller gave two of them, and the file holds the third.
- `check` prints `findings` with the counts `broken` and `waiting`, or null when a main spec or a delta is not text, where it prints no last line either. Reason for null: a 0 would say that nothing is broken, and nothing was read. Its other fields stay those of version 2.

### `check` counts the requirements that are broken and those that wait

The last line of `check` is `read 1 spec and 1 open unit, with 0 requirements broken and 0 waiting: no problem`, and its JSON holds the same two counts.

- Reason: a finding of the kind `waiting` is refused by nothing, so without a count a repository gathers them unseen.
- A count is no problem and changes no exit code. Reason: a finding is written in any branch and says what is known. A refusal for it would stop work that did not cause it, and would be a reason not to write it.
- Requirements are counted, and not sightings. Reason: one requirement has one finding, and a cause that is seen ten times is one thing to settle.
- Both counts are printed when they are 0. Reason: the line then has one form.
- A finding that cannot be read counts for neither. Reason: its problem is in the same output, and what its other lines say of the requirement is not known.
- Rejected: a line for each finding. The files of `findings/` are that list, and the line would come with each run.

### The replay does the three steps on files and commits them

- Each unit of the model touches one requirement, so the spec of the scratch repository gets two, one for `greets` and one for `leaves`, and the delta of a unit modifies its own. `drift` changes the text of both, since in the model it changes every open unit.
- `find` runs `spec-units find thing <requirement> --kind <kind> --seen <text>` and expects 0. `settle` and `close` take out the lines of their kind and remove the file when none is left: the tool has no command for it, and a session does it by hand.
- After each of the three, `findings/` is committed. Reason: without a commit no `base` holds a finding, and `finding-removed` is not looked for in any trace. In the model a unit settles only what it touches, so a `check` that reported a rightly settled finding differs from the model.
- The state on the disk is read from the lines of the files, and compared with `broken` and `waiting`.
- `secondFinding` is compared with whether two files name one requirement. Reason: the model `secondFindingKept` differs from the one as built in that field alone, so without it its replay would find no difference.
- The seed of the traces becomes `0x382e7239`. Reason: with the three steps, 40 traces of the seed `0x5eed` hold no apply after a settling, and 20 traces of `brokenApplied` hold no apply over a broken finding. With the new seed 40 traces of the model as built hold each case that the specs name, and of 20 traces of each model, 18 of `secondFindingKept` and 1 or more of `brokenApplied`, `changedApplied` and `uncheckedApplied` take a step that the tool refuses.
- Rejected: more traces. With the old seed 100 are needed for the first apply after a settling, which makes the replay two and a half times as long.
- These counts were taken from the traces that quint 0.35.0 writes. The replay of 40 traces of the model as built agrees with the binary, and a trace of 20 of each of the six other models differs from it.

## Risks / Trade-offs

- With no open unit, a broken finding can be removed and `check` says nothing. So it is for a finding that was written after the commit in `base`. That a `broken` finding is removed only by a unit that touches its requirement is then a sentence of the skill, and no check.
- `--kind waiting` takes a requirement with another word in its name, and the finding then stands beside the right one. The skill asks to read the findings of the spec first.
- `apply` leaves the `waiting` finding of a renamed requirement under the old name, and `check` passes it. The skill asks the unit to give it the new name.
- A `broken` sighting that was wrong is taken out by a unit with a delta on its requirement, as one that was mended is. The tool cannot tell the two apart.
- A requirement whose name gives a file name that the disk does not take can have no finding, and `find` says so with `unwritable`. The name of the file has 240 bytes at most on a disk that takes 255, because `RealDisk` first writes a new file beside it, whose name is 15 bytes longer.
- `find` takes no requirement whose name begins with two hyphens: it reads such a word as an option, as each command does, and ends with 2.
- The count of `check` says how many requirements wait, and not for how long. A repository can go on with a count that grows.
- A finding that cannot be read stops each unit of the repository at `apply`, until it is mended.
- Two branches that see one requirement for the first time both make its file, and the second one to merge meets a conflict.

## Scenario review

One run searched 24 requirements with 68 scenarios, and returned 118 clauses, 29 of them not shown or shown in part, and 10 behaviors. Its verdicts rest on a reading.

After the counts of `check` were added, a second run searched the six requirements that the counts changed: "Check reads the specs and the open units and changes no file", "Check counts the requirements that are broken and those that wait" and "Check fails a finding that does not fit" of `check`, "Problems are lines with a path" and "With --json a command prints one object" of `output`, and "The readme says where a finding goes" of `repository`. It returned 58 clauses, 11 of them not shown or shown in part, and 3 behaviors. Its verdicts rest on a reading.

Ended: 2026-12-31T09:35:02Z

Ended: 2026-12-31T09:52:46Z

Cut:

- `check`, "Check fails a finding that does not fit": a finding without a sighting "holds its title and besides it empty lines alone". The sentence before it could be read as one that also reports a finding whose only lines are unreadable.

- `findings`: the refusal of an unfit name and the refusal of a place that is unreadable or taken were one requirement in the first draft and are two, because the first gives no file and the second reads one.
- `unit-life`, "The tool does what the model does": taken out of the delta, because the unit changes no sentence of it. What the traces hold of the findings stands under "The replay writes, settles and closes findings".
- `unit-life`, "A model states the life of a unit": the scenario "The model keeps its four rules on the traces" keeps its name and its text, and a scenario of its own shows the two rules of the findings.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids or allows the behavior | What shows or rejects it now |
| --- | --- | --- |
| A sighting is added to a finding of whichever kind, for one that is `waiting` alone | | "A requirement is seen again" |
| A `waiting` finding takes the place of a requirement that the main spec holds under another name | "or when a sighting of the kind `waiting` is for a requirement that the main spec does not hold while it holds another one that gives the same place" | "The place belongs to a requirement of the main spec" |
| A main spec that cannot be read is reported as one that lacks the requirement | "Find adds nothing beside a main spec that it cannot read", a requirement of its own | "The main spec cannot be read" |
| "whatever is checked out", for `main`, a work branch and no branch | | "No unit is open on a shared branch" |
| "`find` reports each fault" | | "The finding holds the marks of a conflict" with two lines; "The finding has no title or is not text" |
| "leaves every file and every folder as it was", for a folder that was made and a finding that is there | | "The file cannot be made after its folder"; "A finding that is there cannot be written" |
| A requirement whose name is too long for a file can have no finding | Allowed: "When the finding cannot be written, `find` reports a problem of the kind `unwritable`" | "The file cannot be made after its folder" |
| The digits and the ends of a name; "reads each file whose name ends with `.md`" | | "A name with a number and marks at its ends"; "Two files in the folders of two specs" |
| The title, the form of a sighting and the empty lines of a finding | | "A finding in another form"; "A finding with empty lines" |
| `check` reads a finding while a unit is open; its spec and its requirement; each line; the count beside other problems | "or no requirement when the title was not read" | "A finding is not in its form"; "A finding with two lines that it cannot read"; "A finding without a sighting" |
| "For each open unit" and "no delta of an open unit" | | "Two units are open" |
| A broken finding is removed with no open unit, or was written after the commit in `base` and is removed again | Allowed: "It reports no removal when no unit is open, when the repository does not hold that commit, and for a sighting that was written after that commit" | "A removal that check cannot see" |
| "or the file when no other sighting is in it", in the message of `apply` | | "The requirements of the unit are broken" |
| `apply` leaves the `waiting` finding of a renamed or removed requirement under the old name | Allowed: "`apply` changes no finding". The skill asks the unit to give it the new name or to take it out | "The requirement of the unit waits"; "The skill is read for the settling of a finding" |
| `apply` files a unit while a finding of another requirement fails `check` | "A finding that `check` fails stops each unit, as every other problem of `check` does" | "A finding of another requirement cannot be read" |
| The six models, each by its rule | | "A broken model is replayed" |
| A find on any branch and with no open unit; who settles; "Neither step changes the other kind" | | "The steps on the findings in the traces" |
| The replay runs the binary for a find, commits, and compares the findings and the second finding | | "A step on a finding is replayed"; "A second finding in the model alone" |
| The skill does not say how to find the name that a waiting requirement has already | "it says to read the findings of that spec first and to take the name that one of them gives it" | "The skill is read for the place of a finding" |
| The skill does not say what is kept of a conflict in a finding | "both sides of a conflict in a finding are kept" | "The skill is read for the place of a finding" |
| The skill names no way to take out a `broken` sighting that was wrong | "a sighting of the kind `broken` that turns out to be wrong is taken out in the same way" | "The skill is read for the settling of a finding" |
| Which units settle a finding, in the skill | | "The skill is read for the settling of a finding" |
| The last line counts beside a whole unit and stays "no problem" | | "A finding beside a whole unit" |
| Two sightings of the kind `waiting` of one requirement count once; a finding that cannot be read counts for neither | | "Requirements are broken and wait"; "A finding that cannot be read is not counted"; "The counts of the findings in the object of check" |
| The path, the spec, the requirement and the empty lines of a finding without a sighting; the count of problems in the last line | | "A finding without a sighting"; "A broken finding of no requirement" |
| A broken finding in the folder of a spec that has no main spec passes | The proposal: `check` fails a broken finding whose requirement the main spec does not hold | "A broken finding of no requirement" |
| The counts are null for a delta that is not text, and stay beside a main spec without its sections | "or null when a main spec or a delta is not text" | "Check meets a file that is not text"; "Check counts beside a main spec without its sections" |
| `check` prints a last line with counts beside a main spec or a delta that is not text | `check` then prints that problem and no last line | "A main spec or a delta is not text" |

Asked:

- none

Dropped:

- `check` reports `requirement-missing` for a broken finding beside a main spec that is text and has no `## Requirements`: allowed by "whose requirement the main spec does not hold". The problem of the main spec is in the same output.
- `output`, "Problems are lines with a path", that a line says what is wrong and that what the command did goes to the standard output: clauses of the main spec as it stood.

- `output`, a proposal that is not text, and the content of the files of the versions 1 to 3: clauses of the main spec as it stood, which this unit does not change and for which it adds no test.
- `unit-life`, the steps to erase a file and to rebase in "A model states the life of a unit": a clause of the main spec as it stood; the rebase is shown by "The runs of a rebase" of the main spec, and the three new steps by "The runs of the findings".
- `unit-life`, "A pass is read as a pass of the model": a sentence of the main spec on how a result is read, which no run can break.

Not searched: the sentences and the scenarios that the table names.
