# Check the format of the code

## Why

Seventeen Rust files of the repository are not in the format that `cargo fmt` gives. An author who runs `cargo fmt` on a change gets those files rewritten with it, and takes the rewriting back by hand so that the change holds only what it is about. Nothing keeps a file in the format: the run of a pull request builds, checks and tests, and does not read the format.

## What changes

- Every Rust file of the workspace is rewritten by `cargo fmt --all`, with the settings that rustfmt has when the repository gives it none. No line of the code changes in what it does.
- The run of a pull request runs `cargo fmt --all --check` with the rustfmt of the release of Rust that the workflow names, and fails when a file is not in the format. The step comes before the tools of the tests are put on the runner, so that a file out of format fails the run in its first minute.

## What stays out

- The findings of a lint stay as they are: neither Clippy nor another reading of the code runs in the workflow.
- The repository gets no file of settings for rustfmt.
- The file `apply-core/src/lib.rs`, which the proof reads, is in the format already and is not rewritten.
