# Proposal

## Why

`spec-units` has no release. A repository that keeps its specs with it takes it as a submodule and builds it with cargo, once in each checkout and once in each run of its checks, so each of them needs Rust. `spec-units --version` prints the commit alone, so the tool tells no version that a repository could write down and follow.

## What Changes

- **Each commit that reaches `main` is released under the version of `Cargo.toml`.** A workflow builds the program for macOS and for Linux, on arm64 and on x64, and publishes the archives with a file of their checksums.
- **A pull request into `main` whose version is not higher than each released one fails its check**, so a forgotten version is found before the merge. The workflow releases a version once, and changes no file of a released one.
- **BREAKING: `spec-units --version` prints the version and the commit**, as `spec-units 0.1.0 (<commit>)`. A caller that read the commit as the second word of the line reads the version there.
- **The README says how the program is installed from a release**, before the way to build it.

What this does not do:

- It changes no other command, and not the `version` of the output of `--json`, which numbers the fields of that output.
- It moves no repository from the submodule to a release.
- It puts no copy of the skill into a release. `skills/spec-units/SKILL.md` is read at the tag of a release.
- It signs no archive with a certificate of Apple, and adds no command that updates the program.

## Impact

- The new spec `releases`.
- The spec `output`: the requirement on `--version`. The spec `repository`: the requirement on the runners of the workflows, and the requirement on the format of the code, whose scenario found no condition on a step of the workflow.
- `.github/workflows/release.yml` is new, and `.github/workflows/check.yml` gets one step and two runners more for its check of workflows.
- `src/main.rs`, and `README.md`: a section on installing, and the sentence on `--version`.
- After the merge into `main`, the release and its tag are public, and a copy that someone took of it stays.
