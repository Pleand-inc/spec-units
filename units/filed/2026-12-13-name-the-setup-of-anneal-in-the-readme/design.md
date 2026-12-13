# Design

## Decisions

### The readme names the command in the paragraph on the test of the proof

- Reason: the section Testing is where a reader meets the tools that the tests call, and the paragraph that names `cargo anneal verify` is the one whose test fails without the toolchain. `cargo anneal setup` with no option installs the archive that its release of `cargo-anneal` fixes, or reuses the one that is there, so the readme names one command and no release of the toolchain.
- Rejected: a section on how each tool is installed, which repeats the guide of each tool; leaving the command to the workflow, which a reader who runs the tests on a computer of their own has no cause to open.
- Cost: the command is written in the readme and in the workflow, and a test holds the two together.

### The tests of the proof keep what they print

- Reason: without the toolchain `cargo anneal verify` ends with 2 and prints a hint that names `cargo anneal setup --local-archive <archive>` and three options, and not the command with no option that fetches the archive. Showing that output in the failure of a test would send the reader to an archive they do not hold.
- Cost: a reader who runs the tests before reading the section sees `left: 2` and no cause.

## What is not tried

`cargo anneal setup` was not run on the computer on which this unit was written, macOS on arm64. On that computer, which holds `cargo-anneal` 0.2.0-alpha.18 and no toolchain, the four tests of `tests/proof.rs` failed with `left: 2`. On the runner of the workflow, Linux on x86-64, the command ran before the tests in the two runs of the pull request that added the workflow, and the four tests passed.

## Scenario review

One run searched 1 requirement and 2 scenarios. It returned 3 clauses, 1 of them not shown, and 2 behaviors.

Ended: 2026-12-12T23:45:42Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The paragraph names `cargo anneal setup` as the command that fetches the toolchain of anneal | | "The paragraph on the test of the proof" names what the command fetches |
| The paragraph names the command and does not say that the tests of the proof fail without the toolchain | The proposal: "says that the tests of the proof fail without that toolchain"; the requirement now says the same | "A computer without the toolchain" |
| The paragraph names the command together with how `cargo-anneal` is installed | The proposal: "The readme does not say how `quint`, Java or `cargo-anneal` are installed"; the requirement "The readme names no command that installs a tool of the tests" now says the same | "The readme is searched for a command that installs a tool" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the sentences that the rows of Added wrote, and the requirement "The readme names no command that installs a tool of the tests".
