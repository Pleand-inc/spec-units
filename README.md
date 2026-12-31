# spec-units

`spec-units` keeps the specs of a repository beside its code, and changes them one unit of work at a time.

A spec says what a part of the repository does, as requirements with scenarios. A unit is the work of one branch: a proposal, a design, and the changes that the work makes to the specs. When the work is done, the tool writes those changes into the specs and files the unit away.

## Places

| Place | Holds |
| --- | --- |
| `specs/<name>/spec.md` | a main spec |
| `units/open/<unit>/` | an open unit: `proposal.md`, `design.md`, `base` and `specs/<name>/spec.md` for each spec it changes |
| `units/filed/<day>-<unit>/` | a unit that was applied on that day |
| `findings/<spec>/<requirement>.md` | a finding: what is known to be broken at a requirement, or to wait there |

## Commands

```sh
spec-units start <name>
spec-units check
spec-units apply [<name>] [--date <YYYY-MM-DD>]
spec-units rebase [<name>] --onto <commit>
spec-units find <spec> <requirement> --kind <broken|waiting> --seen <text>
spec-units --version
```

`start` makes the folder of a unit on the work branch that is checked out, and writes the commit it begins at into `base`. It refuses a name in use, a branch that already holds an open unit, and the branches `develop` and `main`.

`check` reads the main specs, the open units and the findings. It fails when a unit lacks its proposal, its design or a spec delta, when its design holds no section `## Scenario review` with a line such as `Ended: 2026-12-17T09:09:41Z`, when a unit holds `tasks.md` or boxes to tick, when a delta does not fit the main spec, when a requirement has no scenario, and when a finding cannot be read, holds no sighting or says that a requirement is broken that the main spec does not hold. Its last line counts the requirements that are broken and those that wait. A count is no problem and changes no exit code.

`apply` refuses a unit that `check` fails, a unit whose requirements changed in the main spec after it began, and a unit whose requirements are broken. Otherwise it writes the deltas into the main specs and moves the unit to `units/filed/`. It writes the whole result or changes no file.

`rebase` writes a new commit into `base` and changes no other file. Run it after a delta was written again on a requirement that the base branch changed: the command does not read the delta, and from then on `apply` compares with the text at the new commit. `<commit>` is a commit of the base branch that holds the changed requirement and that the work branch took in. The command refuses a revision that names no commit, a commit that is not reachable from `HEAD` and a commit that holds the folder of the unit.

`find` writes what was seen at a requirement, a sighting, into the finding of that requirement. It makes the file at the first sighting, and a second sighting goes into the same file. The kind `broken` is for a requirement that the code does not keep. The kind `waiting` is for what cannot be settled now, because the check needs the merge, because the spec does not hold the requirement yet, or because a person owes an answer. The command needs no open unit. A thing that is met during a unit, and that the unit was not started for, is written as a finding and not into a list outside the repository.

A unit settles the findings of its requirements: `apply` refuses a unit that modifies, removes or renames a requirement with a sighting of the kind `broken`. The unit mends the fault and takes those sightings out by hand, and removes the file when no sighting is left. `check` fails a sighting of the kind `broken` that was removed since the commit in `base` while no delta names its requirement. A sighting of the kind `waiting` stops no unit and is taken out in any branch.

Each command takes `--json` and then prints one JSON object with a `version`. A command ends with 0 when it did its work, with 1 when it refused, and with 2 when it was called wrongly.

## A spec

```markdown
# greeting

## Purpose

The tool greets a person.

## Requirements

### Requirement: The tool greets by name

The tool prints the name of the person.

#### Scenario: A name is given

- **WHEN** a person gives the name Ada
- **THEN** the tool prints Hello, Ada
```

## A delta

```markdown
## ADDED Requirements

### Requirement: The tool greets at night

The tool prints a word for the night.

#### Scenario: The hour is twenty-two

- **WHEN** the hour is twenty-two
- **THEN** the tool prints Good night

## RENAMED Requirements

- FROM: `### Requirement: The tool greets in the morning`
- TO: `### Requirement: The tool greets before noon`
```

A delta may also hold `## MODIFIED Requirements`, with each requirement written whole, and `## REMOVED Requirements`. A delta that makes a new spec starts with `## Purpose`.

## A finding

```markdown
# The tool greets by name

- broken 2026-12-30: Ada is greeted as ADA
- waiting 2026-12-31: the greeting in the log of the release
```

The name of the file is the name of the requirement in lower case, with a hyphen for each run of characters that are neither letters nor digits: `findings/greeting/the-tool-greets-by-name.md`.

## Installing

A release holds the built program and needs no Rust. These commands put the program of the latest one into the current folder, and stop when the archive differs from its checksum. `system` is `darwin-arm64`, `darwin-amd64`, `linux-arm64` or `linux-amd64`. The programs for Linux need the C library of Ubuntu 24.04 or a newer one.

```sh
system=darwin-arm64
from=https://github.com/Pleand-inc/spec-units/releases/latest/download
curl -fLO "$from/spec-units-$system.tar.gz" &&
  curl -fLO "$from/SHA256SUMS" &&
  shasum --algorithm 256 --ignore-missing --check SHA256SUMS &&
  tar -xzf "spec-units-$system.tar.gz"
```

For one version, write `releases/download/v0.1.0` with its number in place of `releases/latest/download`.

## Building

```sh
cargo build --release --locked
```

The binary has no dependency beyond the standard library, and it calls `git`. `spec-units --version` prints the version of the package and the commit it was built from.

## Testing

```sh
cargo test --workspace
```

The tests call `git`, `quint` and `cargo-anneal`, and the search of the model needs Java.

A test replays traces of the model `models/unit-life.qnt` against the binary, and six changed models must each differ from it. Name the `quint` to use in `QUINT` when it is not on the `PATH`.

A test runs the runs of the model: the model as built refuses each step that breaks a rule, and each of the six changed models reaches a state that breaks the invariant. Another searches every state of the model with `quint verify` and TLC: the model as built has to pass, and each changed model has to give a counterexample. `quint` fetches the checker the first time, and the search covers the model, with its two names of units, its two requirements and its four branches, not the binary.

A test runs `cargo anneal verify` on `apply-core`, and nine changed cores each have to fail it. Run `cargo anneal setup` once before the tests: it fetches the toolchain of anneal, and the tests of the proof fail without it. The toolchain is built for x86-64 Linux with glibc alone. On another computer `cargo anneal setup` fetches nothing and the tests that run `cargo anneal verify` fail; the check of a pull request runs them. Name the `cargo-anneal` to use in `CARGO_ANNEAL` when it is not on the `PATH`. The proof was written against `cargo-anneal` 0.2.0-alpha.18.

## Linting

```sh
node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml
```

The lint is a script of `code-checks`, which the repository holds as a submodule: Clippy with the levels and the settings of `code-checks`, and a check of the text of each Rust file. The command needs the submodule checked out, Node 26.15.0, pnpm 12.26.0 and the packages of `code-checks`. `git submodule update --init` checks the submodule out, and `pnpm install --frozen-lockfile --ignore-scripts`, run in `code-checks`, installs the packages.

## What is proven

`apply-core` holds the rules that `apply` follows for each requirement of a main spec. `apply-core/proof/Spec.lean` states four of them in Lean 4, and `apply-core/proof/Proof.lean` proves them of the compiled functions:

| Rule | Statement |
| --- | --- |
| `is_modified` | it is true for the requirement that a modify names, and false for every other |
| `body_after_modify` | it gives the new text when that answer is true, and the text as it was when the answer is false |
| `stays_after_remove` | the named requirement goes, and every other stays |
| `name_after_rename` | the named requirement takes its new name, and every other keeps its name |

```sh
cd apply-core
cargo anneal verify --request request.json
```

The proof stops at these four functions. The functions that walk the list of requirements and call the rules are not proven, the one that hands the answer of `is_modified` to `body_after_modify` among them, and neither is the adding of a requirement: anneal 0.2.0-alpha.18, the release the proof is written against, reads no function that builds a list. The tests of `apply-core` cover them.

## The skill

`skills/spec-units/SKILL.md` is a skill for a coding agent. It gives the 12 steps of a session in four stages.

## Licence

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)) or the MIT license ([LICENSE-MIT](LICENSE-MIT)), at your option.
