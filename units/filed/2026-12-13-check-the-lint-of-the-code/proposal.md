# Check the lint of the code

## Why

The repository `Pleand-inc/code-checks` holds a lint of Rust: Clippy with a list of levels and settings, and a check that reads the text of each Rust file for forms that Clippy does not report. At the commit that this unit begins at, that lint reports 145 findings of Clippy and 26 of the text check in this repository: an index or a slice that can end the program in the middle of a function, a number cut with `as`, a result dropped into an underscore, a type that borrows its text, a function of six arguments. One of them is in `body_after_modify`, a function that the proof reads. Nothing runs the lint on a pull request, so a change brings such a form in without a word.

## What changes

- Each finding is answered by code that makes it untrue, and by no attribute, table or file that lowers a level. The binary prints what it printed and ends with the numbers it ended with.
- `body_after_modify` took four arguments, one more than the lint lets a function take. It becomes two proven functions: `is_modified`, which says whether a requirement is the one that a modify names, and `body_after_modify`, which takes that answer, the text and the new text. `Spec.lean` and `Proof.lean` are rewritten for the four functions, and each half of what is proven of a function has a changed core that fails the proof.
- The functions of `apply-core` that the proof does not read no longer read the list by an index.
- The tests of the commands become one test binary, `tests/commands`, so that no helper is left unused by a binary and no attribute hides it. The tests share no counter and no lock, and read JSON into types of their own.
- The repository takes `code-checks` as a submodule. The run of a pull request checks it out, puts Clippy and pnpm on the runner, installs the packages of `code-checks` from its lock file, and runs `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml`. The run fails when the lint reports a finding.
- The run runs `cargo fetch --locked` before the lint. Clippy, which the lint runs without `--locked`, writes a lock file that fits in place of one that does not, and the build of the run would pass on it.
- The readme says how to run the lint, and names the four proven functions.

## What stays out

- The levels and the text check are those of `code-checks` at the commit of the submodule. This unit adds no lint of its own and changes none.
- `cargo mutants` and the comment check of `code-checks` are not run by the workflow.
- The functions that walk the list of requirements stay unproven.
