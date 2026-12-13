# Design

## Decisions

### The readme says what the toolchain is built for, in the paragraph on the test of the proof

- Reason: that paragraph is where the readme tells a reader to run `cargo anneal setup`, and a reader on another computer runs it and gets nothing. The sentence gives the kind of computer in the words of the tool, "x86-64 Linux with glibc", so that a reader can set the message of the tool beside it.
- Rejected: leaving it to the message of the tool, which a reader meets only after following the readme, and which says nothing of the tests; a list of the computers that were tried, which is the history of one unit and not what a reader needs.
- Cost: the sentence repeats a limit of one release of a tool. When a release of `cargo-anneal` is built for another computer, the sentence is stale, and its test holds the sentence and not the tool.

### The readme says that the setup fetches nothing on another computer

- Reason: the sentence that tells a reader to run `cargo anneal setup` stays, and it is the first step at which a reader on another computer fails. The proposal names that step as the failure that the readme leads into.
- Rejected: telling only readers on x86-64 Linux to run the command, which leaves a reader on another computer to work out what happens when they run it.

### The tests that run `cargo anneal verify` are not skipped on another computer

- Reason: a test that is skipped passes without a word, and `cargo test --workspace` would then end with 0 on a computer that verified nothing.
- Rejected: an attribute that leaves those tests out where the toolchain is not built for the computer.
- Cost: on such a computer `cargo test --workspace` ends with a failure, and the tests of `tests/repository.rs`, which come after those of `tests/proof.rs`, run only with `--no-fail-fast`.

### The readme says that the check of a pull request runs those tests

- Reason: a reader who cannot run them learns where a change of theirs is verified. The requirement "Each pull request is built, checked and tested" holds the runner of Linux on x86-64 and the command `cargo test --workspace`.
- Rejected: a way to run the proof in a container, which the next section shows refused.

## What is not tried

Run on macOS on arm64 with `cargo-anneal` 0.2.0-alpha.18 on 2026-12-13: `cargo anneal setup` printed "error: the downloadable alpha toolchain requires x86-64 Linux with glibc". At the commit 6dbd0ad of the unit `check-the-lint-of-the-code`, `cargo test --workspace --no-fail-fast` on that computer passed five tests of `tests/proof.rs` and failed the ten that run `cargo anneal verify`. In a container of Linux on x86-64 that the computer runs through Rosetta, `cargo anneal setup` fetched the toolchain and `cargo anneal verify` ended with 2: "loaded executable mapping /mnt/lima-rosetta/rosetta does not belong to verified sysroot". On the runner of the workflow, the fifteen tests passed in the run 49083555712.

No other computer was tried: not Linux on arm64, not Linux with another C library, not Windows. For those the sentence of the readme rests on the message of the tool.

Each of the five scenarios has a test in `tests/repository.rs`. In a copy of the repository, the readme was changed five times, once for each: without the sentence on what the toolchain is built for, without the words on the setup, on the tests and on the check of a pull request, and with a container to run the proof in. Each time the test of that scenario failed and no other.

## Scenario review

One run searched 1 requirement and 3 scenarios. It returned 3 clauses, 0 of them not shown, and 2 behaviors.

Ended: 2026-12-13T08:52:19Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The paragraph says the three things and adds a way to run the proof on another computer, such as a container | The proposal: "The readme names no way to run the proof on another computer"; the requirement now says the same | "The readme is searched for a way to run the proof on another computer" |
| The paragraph still tells every reader to run `cargo anneal setup` and says nothing of what the command does on another computer | The proposal: "`cargo anneal setup` of `cargo-anneal` 0.2.0-alpha.18 fetches nothing", and "A reader on such a computer follows the readme into that failure"; the requirement now says that the paragraph says it | "The setup on another computer" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios "The setup on another computer" and "The readme is searched for a way to run the proof on another computer", and the sentences of the requirement that they show.
