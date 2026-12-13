# Design

## Decisions

### The format is the one that rustfmt gives without settings

- Reason: an author who runs `cargo fmt` with no file of settings gets the format of the repository, and a reader of the code meets the format that most Rust code is in. The format moves with the release of rustfmt, so the workflow checks it with the rustfmt of the release of Rust that it names, 1.100.1, and installs that component with the toolchain.
- Rejected: a file of settings that keeps the lines as they are written now, which would have to say for each of 35 places why it differs.
- Cost: a new release of Rust in the workflow can ask for the code to be formatted again, in the pull request that raises the release.

### The command names every package of the workspace

- Reason: `cargo fmt` without `--all` reads the package at the root, and the workspace holds `apply-core` beside it. With `--all` the check reads both, so a later change of the core is held to the format too.
- Cost: none found. `apply-core/src/lib.rs` is in the format now.

### The step is the one right after Rust is put on the runner

- Reason: the check of the format needs Rust and nothing else, and ends in seconds. The steps that put `quint`, Java and `cargo-anneal` on the runner take minutes, three of them for the toolchain of anneal. As the next step after Rust, with no condition on it, the check fails a run for a file out of format before any of those steps starts, whatever is added to the workflow later.
- Rejected: a step after the tests, which says that a file is out of format after six minutes.
- Cost: a run that fails on the format says nothing of the build and the tests of that commit.

### Nothing in the repository changes what rustfmt does

- Reason: the check holds the code to one format only while nothing else sets that format. A file `rust-toolchain.toml` would have the step run the rustfmt of another release than the one the workflow installs, and an attribute of rustfmt on an item would keep that item out of the check. The repository holds neither, and a test keeps it so.
- Cost: an item that reads better in another layout than the one rustfmt gives is written as rustfmt gives it.

### What the command ends with is shown by running it, not by a test

- Reason: a test that runs `cargo fmt` would make `cargo test` call rustfmt, a tool that the readme does not name among those the tests call, and the step of the workflow runs the command for each pull request anyway. The tests read the workflow instead: its command, its place, that no step holds a condition and that no step holds `continue-on-error`, which would let the run go on after the command ends with another number.
- Cost: the two scenarios on what the command ends with are seen in a run of the command, on a computer or on the runner, and `cargo test` passes on a file that is out of format.

### One commit holds the rewriting and nothing else

- Reason: the rewriting touches 17 files and changes no line in what it does. A commit that holds it alone is read as that, and the commit that adds the step and its tests is read apart from it.

## What depends on what

`rustup` fetches the component `rustfmt` with the toolchain, from the same place.

## What is not tried

No run of the workflow has run `cargo fmt --all --check`. The pull request of this unit is the first one. On the computer on which this unit was written, which holds Rust 1.100.1 and rustfmt 1.11.0, the command named 17 files at the commit that the unit begins at.

## Scenario review

One run searched 2 requirements and 6 scenarios. It returned 8 clauses, 3 of them not shown or shown in part, and 1 behavior.

Ended: 2026-12-13T00:53:06Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The workflow runs the command for each pull request: a condition on the step would pass every scenario | | "The step runs for each pull request"; the requirement now says that the step holds no condition. A filter on the event is rejected by the scenario "A pull request is opened or gets a commit" of the main spec |
| With the rustfmt of the release that the workflow names: a file that names another toolchain would pass | | "No file names another toolchain" |
| A step that takes minutes is put between Rust and the check of the format | The proposal: "so that a file out of format fails the run in its first minute"; the requirement now says that the step is the one right after Rust is put on the runner | "The place of the step" |
| The format is the one that rustfmt gives without settings: an attribute of rustfmt in a Rust file would pass | | "The code is searched for an attribute of rustfmt"; the requirement now names the attribute |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the sentences that the rows of Added wrote.
