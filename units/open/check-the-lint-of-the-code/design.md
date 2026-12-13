# Design

## What the lint reports

Counted at the commit that the unit begins at, with the levels of `code-checks` at 98b4276 given to Clippy as warnings so that it reads every crate, and with the text check of the same commit.

| Finding of Clippy | Count | Answer |
| --- | --- | --- |
| A function or a method without `#[must_use]` | 45 | The attribute |
| An index or a slice, one of them of a string | 41 | An iterator, `get`, `split_at_checked`, `strip_prefix`, or a failure where the place can be missing |
| `serde_json::Value`, an atomic counter, a `Mutex` | 18 | The decisions on the tests below |
| A function of more than three arguments | 7 | The work of the function split |
| A function of more than 100 lines | 4 | The work of the function split |
| `as`, one of them a cast that can wrap | 4 | `From` or `TryFrom` |
| What the help of the lint writes out, in 14 kinds | 26 | The code that the help gives |

| Finding of the text check | Count | Answer |
| --- | --- | --- |
| A value dropped into an underscore | 12 | The result is read: 3 in the source, 9 in the tests |
| An assertion outside test code | 10 | The file of tests starts with `#![cfg(test)]` |
| A lifetime with a name | 3 | The type owns its text, and the function returns a value that its caller owns |
| An attribute that lowers a level | 1 | The decision on one test binary below |

## Decisions

### The lint is the script of `code-checks`, taken as a submodule

- Reason: the script runs Clippy with the levels and the settings of `code-checks` and adds the text check, so the run of a pull request holds the code to what the other repositories of Pleand are held to, at the commit that the submodule names. A clone holds the lint, so an author runs the command that the workflow runs.
- Rejected: a second checkout of `code-checks` in the workflow alone, which leaves a clone without the lint. A table of lints in `Cargo.toml` with `cargo clippy` in the workflow, which leaves the text check out, lets the levels drift from those of `code-checks`, and is itself a form that the text check refuses. No step, which lets a pull request bring a finding back unseen.
- Cost: the script reads its levels with `zod`, so the packages of `code-checks` are installed before it runs: Node and pnpm join the tools of the workflow, and an author who runs the lint needs both. The install fetches every package that `code-checks` names for its other checks, 391 MB on the computer on which this unit was written.

### The packages of `code-checks` are installed from its lock file, and no script of a package runs

- Reason: `pnpm install --frozen-lockfile --ignore-scripts`, run in `code-checks`, installs what the lock file of that commit names and nothing newer. Without `--ignore-scripts` the install runs the script `prepare` of `code-checks`, which sets the hooks of git of the checkout it runs in.
- Cost: none found. The lint ran after such an install in a copy of this repository.

### The step of the lint comes after Node and before the tools of the tests

- Reason: the lint needs Rust with Clippy, Node and pnpm, and nothing that the tests call. `quint`, Java and `cargo-anneal` take minutes to put on the runner. Placed before them and with no condition, the step fails a run for a finding before those minutes are spent.
- Cost: a run that fails on the lint says nothing of the build and the tests of that commit.

### The submodule follows the branch `main` of `code-checks`

- Reason: `main` of `code-checks` takes merges of its `develop` and nothing else, and no commit of it goes away. A commit of a work branch that is squashed and deleted is held by no branch afterwards. `.gitmodules` names `main`, as the two other repositories of Pleand that take `code-checks` as a submodule do, so `git submodule update --remote` moves the submodule along that branch.
- Cost: a check that is merged into `develop` of `code-checks` reaches this repository after the release of `code-checks` into `main`.

### A step stops the run at a lock file that does not fit, before the lint

- Reason: the lint runs Clippy without `--locked`. On a copy of the repository whose `Cargo.toml` named a crate that `Cargo.lock` did not hold, Clippy wrote the lock file again, and `cargo build --release --locked` then ended with 0: placed before the build, the lint would let the run pass on a lock file that the pull request does not hold. `cargo fetch --locked` ended with 101 on that copy and changed no file, and with 0 on the repository as it is.
- Rejected: the lint after the build, which gives up failing a run for a finding before the tools of the tests are put on the runner.
- Cost: one more step, which fetches the crates that Clippy would fetch next.

### The workflow names the release of Node and of pnpm

- Reason: the lint is a script of TypeScript that Node runs without a build, and pnpm installs its packages. The requirement on releases names the tools whose release decides what a run does, and with this step Node and pnpm are two of them. The workflow already names a release of Node, for `quint`; the requirement did not say so. The release of pnpm is the one that `package.json` of `code-checks` names at the commit of the submodule, 12.26.0.
The release of Node stays the one that the workflow names for `quint`, 26.15.0: `package.json` of `code-checks` names 26.14.0, and the install and the lint ran under 26.15.0 on the computer on which this unit was written. `npm install --global` puts pnpm on the runner, as it puts `quint` there.
- Cost: no test compares the releases with those of `code-checks`, since it would read a file of the submodule and fail in a clone that has not checked the submodule out. A submodule moved to a commit of `code-checks` that needs another Node or pnpm needs the releases of the workflow moved with it.

### The readme names one command that installs

- Reason: the main spec forbids the readme a command that installs `quint`, Java or `cargo-anneal`, and its test refused every command of the readme with the word `install`. The readme now names `pnpm install --frozen-lockfile --ignore-scripts`, which installs the packages of `code-checks` and none of those tools. The test holds the commands of the readme with that word to this one command.
- Cost: none found. The requirement of the main spec is unchanged.

### `body_after_modify` becomes two proven functions

- Reason: the lint lets a function take three arguments, and the rule of modify reads four values: the name of the requirement, the name that the modify gives, the text and the new text. `is_modified(name, modified)` answers whether the two names are the same, and `body_after_modify(is_modified, body, new_body)` gives the new text for `true` and the text for `false`. Both take words and a boolean, which the capture of anneal reads under the profile that the proof is written in. A trial on the runner verified a core split this way with a spec and a proof of its own, and failed two changed cores, one with the comparison turned and one that gives every requirement the new text.
- Rejected: `body_after_modify` taking the requirement as one value. In the same trial the capture of that core changed to another profile of anneal, for which the spec and the proofs of all three functions would be written again in other forms; that was not tried. Four arguments with the finding silenced, which the lint refuses.
- Cost: the proof said of one function that the named requirement takes its new text and every other keeps its text. It now says of `is_modified` that it is true for the same name and false for any other, and of `body_after_modify` that it follows the answer it is given. The call that hands the answer of the first to the second is in the function that walks the list, which is tested and not proven, as it was before.
- The trial named the two functions otherwise. The proof of this unit is its proof with the names of this unit, and the pull request of the unit is its first run under those names.

### The functions that walk the list are written with iterators

- Reason: they index the list inside a loop, which the lint refuses. The same trial verified a core in which these five functions use iterators and carry `#[must_use]`, with the proof unchanged: the request names the proven functions alone, and the capture of the others is not read.
- Cost: none found. The specs hold the functions to what they return and to the rules they call, and the lint to no index; another form without an index would pass both.

### Each half of a proven statement has a changed core that fails the proof

- Reason: a core whose comparison is turned breaks both halves of a statement, so it fails a spec in Lean that states one half alone. A core that is true for every pair of names, and one that is false for every pair, each break one half. The test of the proof runs nine changed cores: two for `is_modified`, two for `body_after_modify`, three for the rule of remove and two for the rule of rename.
- Cost: nine runs of `cargo anneal verify` that fail, where there were three.

### The tests of the commands are one test binary

- Reason: `tests/apply.rs`, `check.rs`, `json.rs`, `life.rs` and `start.rs` each take the module `tests/common` in, and each leaves some of its helpers unused. `#![allow(dead_code)]` hides that from the compiler, and the lint refuses the attribute. As modules of one binary, `tests/commands/main.rs`, every helper has a caller in the binary that holds it.
- Rejected: a crate of helpers beside the tests. Its functions hold assertions, and outside test code each would return a failure of an `enum` for the tests to unwrap, in every call. A copy of the helpers in each file.
- Cost: `cargo test --test apply` names no binary any more; the tests of one file are `cargo test --test commands apply::`. The file that holds the fields of the output stays `tests/fields/version-2.txt`.

### A test shares no counter and no lock

- Reason: the lint refuses a value that two owners change. The counter gave each folder of a test a number; the folder is named by the process, the thread of the test and its label instead. The lock kept the searches of every state from running at once, since each starts a server on the same port; one test runs the five searches one after another instead.
- Cost: the search of the model as built and the searches of the four changed models are one test, so the first that fails hides the others.

### A test reads JSON into a type of its own

- Reason: the lint refuses `serde_json::Value`. The test of the model reads a trace of `quint` into types that name the fields it reads, filled by `serde`, which joins the crates that the tests alone use. The test of the fields of the output reads any output of the tool on purpose: it gathers each path and its kind and compares them with the file held for the version. Its type is an `enum` of the six kinds of JSON that the test tells apart.
- Rejected: a type for the output of each command in the test of the fields. A field that the type does not name would be left out of what the test gathers, and the test is there to find it.
- Cost: one test file holds a type that takes any JSON.

### A clean-up that fails is told

- Reason: three places of the source drop the result of removing what a failed write left: the new file of a spec in `apply`, and the file `base` and the folder of the unit in `start`. The lint refuses a dropped result. Each place removes what is there and, when the removal fails, adds that failure to the problem it reports.
- Cost: no scenario shows it, and the specs say nothing of a write that fails in `start`. A test shows that `start` leaves nothing where the folder cannot be made, and another that a write of `apply` that cannot take the place of a folder leaves no new file. No test shows a removal that fails: it would need a disk on which a write and the removal after it both fail.

### Nothing else of what the binary does changes

- Reason: the other answers change how the code is written. An index becomes a place that can be missing only where the code already checked the length, and a number is converted where it was cut. The tests of the commands keep their assertions, and the test of the fields compares every field of the output with the file held for the version.
- Cost: a place that the code reached with an index and that cannot be missing now has a branch for the missing place, which no test reaches.

## What depends on what

The checkout of a pull request fetches `code-checks` from GitHub, a public repository, with no token beyond the one that reads this repository. pnpm fetches the packages of `code-checks` from the registry of npm. `rustup` fetches Clippy with the toolchain.

Home holds this repository as a submodule and builds its binary; the submodule of this repository is not needed for that build.

## What is not tried

No run of the workflow has run the lint or verified the core of this unit; the pull request of the unit is the first. The time of the install and of Clippy on the runner is not measured.

`cargo anneal verify` runs on Linux on x86-64 alone, and the ten tests that call it fail on the computer on which the unit was built. There, the Lean of the toolchain of anneal checked `Proof.lean` against the capture that the trial took of its core, with the name of one function changed to the name of this unit. It passed that capture. It failed each of nine captures changed by hand as the nine changed cores change the core, with an answer that is the same for every pair of names written as the comparison of a name with itself. What `cargo anneal verify` captures from each changed core, and whether it ends with 1 for it, is not tried.

No test looks for the commit of the submodule in the branch `main` of `code-checks`: it would need the history of that branch, which a checkout of the workflow does not fetch. The commit was looked for by hand when the submodule was added.

`cargo mutants` ran on the two crates, with the tests of the crates and of the commands and without the replay of the model. Two changes of the code stay that no test notices. One gives `start` an empty list of what a removal left, which differs from the code only when a removal fails. The other takes the text between the backticks of a rename as the name whether or not it starts as a heading, in a function that this unit does not change; the specs do not say what a rename names when its backticks hold no heading.

## Scenario review

One run searched 9 requirements and 30 scenarios. It returned 39 clauses, 16 of them not shown or shown in part, and 8 behaviors.

Ended: 2026-12-13T06:32:23Z

Cut:

- `repository`, split: what the run does before the lint (the checkout of the submodule, Clippy, pnpm and the install of the packages) was written as a requirement of its own, "The run puts on the runner what the lint needs", apart from "The run checks the lint of the code", which keeps the command, its condition, its place and what fails the run.
- `repository`, taken out: the scenario "The release of pnpm in code-checks and in the workflow" and the sentence it showed, under "The workflow names the release of each tool". Its test would read `code-checks/package.json`, a file of the submodule, so `cargo test` would fail in a clone that has not checked the submodule out. The design holds the release and the cost.
- `apply-core`, written: the scenario "A requirement is modified in a list" under "The list functions call the proven rules and are tested", for the alternative of modifying, which had none; the call that joins the two proven functions of modify is in that list function.
- `apply-core`, written: the scenario "The arguments of the proven functions", for the clause that each takes three arguments or fewer.
- `apply-core`, kept under their names: the four scenarios of "The rules for one requirement are proven" of the main spec; "The core is verified" now says four functions.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `is_modified` is true for the named requirement, shown together with its other half by a core with the comparison turned | | "No requirement is the one that a modify names" and "Every requirement is the one that a modify names", in place of "A modify names every other requirement", which turned the comparison |
| A remove takes out the named requirement, and keeps every other, each shown together with the other | | "A remove keeps the named requirement", "A remove takes out every requirement" |
| A rename gives the named requirement its new name | | "A rename leaves the name of the named requirement" |
| `body_after_modify` gives the new text when the answer is true | | "A modify leaves the text of the named requirement" |
| The proof holds no `sorry` | | "The proof is searched for sorry" |
| `body_after_modify` takes the requirement, the modify and the answer | The proposal: "`body_after_modify`, which takes that answer, the text and the new text"; the requirement now says so | "The rule of modify is given an answer" |
| The list functions call the proven rules, and the function that modifies hands the answer of `is_modified` to `body_after_modify` | | "The list functions are read" |
| The list functions and the adding are not proven | | "The functions that the proof reads" |
| Tests of the crate cover them; removing takes out one | | "A requirement is removed from a list", "The tests of the crate" |
| The readme names what is proven of each function, the command and the release of anneal | | "What the readme gives of the proof" |
| The lint of Rust is the script `scripts/lint-rust.ts` of the submodule | | "The script of the lint" |
| The submodule names a commit of a work branch of `code-checks` that is later squashed and deleted | `.gitmodules` of the two other repositories of Pleand that take `code-checks` names the branch `main`; the requirement now says that the commit is one of that branch | "The submodule is read", "The commit of the submodule" |
| The step of the lint runs at the root of the repository | | "The folder of the step of the lint" |
| Clippy reports a finding in a crate of the workspace, tests included, shown for the source alone | | "Clippy reports a finding in the core", "Clippy reports a finding in a file of tests" |
| Clippy writes a lock file that fits in place of one that does not, and the build of the run passes on it | The main spec: "`cargo build --release --locked` builds the binary from a clone"; a requirement of its own now puts `cargo fetch --locked` before the lint | "The step before the lint", "A lock file that does not fit", "A lock file that fits" |
| The checkout of the submodule and Clippy come before the step of the lint | | "The checkout takes the submodule in" and "The Clippy of the release" now name the order |
| The readme says "Node" and a reader with an older Node gets an error from the command | The proposal: "The readme says how to run the lint"; the requirement now says Node and pnpm of the releases that the workflow names | "The releases of Node and of pnpm in the readme and in the workflow" |
| The tests of the commands stay separate binaries beside `tests/commands/life.rs` | The proposal: "The tests of the commands become one test binary, `tests/commands`"; a requirement of its own now says so | "The files of the tests", "The modules of the test binary", "The helpers have one binary" |
| The workflow names no release for the toolchain of anneal | | "The toolchain of anneal" |
| The releases of Node and of pnpm of the workflow differ from those that `package.json` of `code-checks` names | None forbids it. The requirement now allows it: "whether or not `package.json` of `code-checks` names the same"; the decision on the releases gives the run that it rests on | "The releases of the tools", "The releases on the runner" |

Asked:

- none

Dropped:

- The list functions loop over positions and read with `get`: the proposal said "written with iterators in place of an index" and now says that they "no longer read the list by an index", which is what the lint holds them to. The decision on the list functions says that another form without an index passes.

Not searched: the requirements "The run stops at a lock file that does not fit before the lint" and "The tests of the commands are one test binary", and each scenario that the table names.
