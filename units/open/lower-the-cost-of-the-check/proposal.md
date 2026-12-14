# Lower the cost of the check

## Why

The run of a pull request builds `cargo-anneal` from its source each time. In run 49220954510 the step that puts `cargo-anneal` and its toolchain on the runner took 118 s of a run of 301 s: 96 s to build the binary and 22 s to fetch the toolchain. The five runs before it took 226 to 301 s. The binary is the same for one release of `cargo-anneal` on one kind of runner.

`code-checks`, which this repository takes as a submodule, holds a check of workflows: `node code-checks/scripts/check-workflows.ts --runner <label>` names a job on a runner that the repository does not allow, and a step that saves a cache in a workflow that no push starts. The repository runs the lint of `code-checks` and not this check.

## What changes

- A second workflow, `.github/workflows/keep-the-tools.yml`, runs on a push to `develop` that changes the workflow of pull requests or itself. It builds the release of `cargo-anneal` that the workflow of pull requests names, and saves the binary in a cache of GitHub under a key that holds that release.
- The run of a pull request restores that cache, and builds `cargo-anneal` only when the binary that it restored does not print the release that the workflow names. It saves no cache, so a pull request from a fork fills no cache that another run reads.
- The run of a pull request runs the check of workflows of `code-checks` with the runner `ubuntu-24.04`, the one runner that the two workflows use.

## What stays out

- The toolchain of anneal: `cargo anneal setup` fetches it in each run, in 22 s.
- A cache of the build of the repository, or of the other tools.
- The runner: `cargo anneal setup` fetches a toolchain built for Linux on x86-64 with glibc alone, and a public repository is not billed for its minutes.
- A cache that GitHub removed: GitHub removes a cache that no run read for 7 days, and nothing saves the binary again until a push to `develop` changes one of the two workflows. Until then a run builds `cargo-anneal` as before.
- A run of a pull request into `main`: GitHub gives such a run the caches of `main` and not those of `develop`, so it builds `cargo-anneal` as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `repository`: the run of a pull request restores the binary of `cargo-anneal` and runs the check of workflows, and a workflow on a push to `develop` keeps that binary.

## Impact

- Files of this repository: `.github/workflows/check.yml`, a new `.github/workflows/keep-the-tools.yml`, `tests/repository.rs`, `specs/repository/spec.md` through the unit.
- No setting of GitHub changes. A cache of GitHub is made by the first push to `develop` after the merge, which this unit is.
- Delegated runs: one, which searches the scenarios of the delta.
