# Design

## Context

What was read and run on 2026-12-14, with this repository at `develop` 76e33f3 and the submodule `code-checks` at 1d8617a:

- `.github/workflows/check.yml` holds one job on `ubuntu-24.04`, started by `pull_request` alone. It names `ANNEAL_RELEASE: 0.2.0-alpha.18` and puts `cargo-anneal` on the runner with `cargo install cargo-anneal --version "$ANNEAL_RELEASE" --locked` and `cargo anneal setup`.
- Run 49220954510 took 301 s. The step of `cargo-anneal` took 118 s: the build ended with `Finished release profile ... in 1m 36s` and `Installing /home/runner/.cargo/bin/cargo-anneal`, and the setup printed `Installed Anneal toolchain at /home/runner/.cache/anneal/toolchain/<hash>` 22 s later. `cargo test --workspace` took 139 s. The five runs before it took 226 to 301 s.
- On a Mac, `cargo anneal setup` of 0.2.0-alpha.18 said `the downloadable alpha toolchain requires x86-64 Linux with glibc`.
- The repository is public, its default branch is `main`, and it holds no cache of GitHub (`gh api repos/Pleand-inc/spec-units/actions/cache/usage`: 0 caches).
- `code-checks` at 1d8617a holds `scripts/check-workflows.ts`. After the packages of the lint were installed in `code-checks/`, `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04` at the root printed nothing and ended with 0.
- The design of the filed unit `2026-12-13-check-pull-requests` decided "The run reads the repository and leaves nothing behind but its log", and rejected "a cache of the build or of the tools, which a run of a fork could fill". `tests/repository.rs` holds `the_workflow_saves_no_cache_and_uploads_no_file`, which fails on any word `cache` in the workflow, and `the_workflow_holds_no_condition`, which fails on a line that starts with `if:`.
- The documentation of GitHub on the caches of dependencies: a run restores a cache of its own branch, of the default branch, and, for a pull request, of its base branch.

The work is `prepare-low-cost-ci` of Home. Its decisions: the work lowers the price of a runner minute and the length of a run; a check of workflow files of `code-checks`, which each repository runs with the runners it allows, keeps the limit; for `cargo-anneal`, a workflow on a push to `develop` writes the cache, only on a push that changes the file that sets the release, while a run of a pull request restores it and does not save. That decision was asked with the sentence of the design above among its facts.

The level is the code level of `disciplines/design/software-design.md` of Home: the unit changes the workflows and their tests, and no code of the tool.

## Goals / Non-Goals

**Goals:**

- A run of a pull request into `develop` does not build `cargo-anneal` when its release has not changed.
- No run of a pull request, from a fork or from a branch, writes something that another run reads.
- The two workflows are checked for their runner and their caches in each run of a pull request.

**Non-Goals:**

- The toolchain of anneal, the build of the repository and the other tools.
- A runner other than `ubuntu-24.04`.

## Decisions

### A workflow of its own keeps the binary, on a push to `develop`

- Reason: a push to `develop` comes from a merge, which a member of the organization makes, so a run of a fork fills no cache. GitHub gives the caches of `develop` to a run of a pull request into `develop`. The workflow of pull requests keeps its one event and its run without conditions, which its tests hold.
- Rejected: the event `push` in the workflow of pull requests, with a step that saves on a push alone. It needs a condition on the step and runs the build and the tests once more on each such push.
- Rejected: `actions/cache` in the workflow of pull requests. It saves at the end of a run of a pull request, which a fork can start.

### A cache that GitHub removed is not saved again before the next change of a workflow

- Decided with the work. Reason not recorded beyond the facts given with the question: the repository is public and its runs are not billed, and a run without the cache builds `cargo-anneal` as every run does before this unit.
- Rejected: a run of `keep-the-tools` once a week that reads the cache and saves it again when it is gone.
- Cost: after 7 days in which no run read the cache, each run builds `cargo-anneal` until a push to `develop` changes one of the two workflows.

### The workflow that keeps the tools reads the release from the workflow of pull requests

- Reason: the requirement "The workflow names the release of each tool" and its test hold one release of `cargo-anneal`, in `check.yml` and in the readme. A second place for it would be a third to raise by hand.
- Cost: the workflow that keeps the tools reads a line of `check.yml` by its form, `  ANNEAL_RELEASE: <release>`.

### The cache holds the binary and not the toolchain

- Reason: the build takes 96 s and the fetch of the toolchain 22 s. The size of the toolchain was not read, and a cache of the binary alone saves the larger part.
- Rejected: the toolchain in the cache. Its size would be read on a runner first.

### The step builds `cargo-anneal` when the binary does not print the release

- Reason: the cache holds the binary and not the record of `cargo install`, so `cargo install` would build again on a binary that it did not install. `cargo anneal --version` prints `cargo-anneal <release>`, which the step that checks each release already reads.
- The check is a command of the shell inside the step, and no condition of the step.

### The run of a pull request checks the workflows

- Reason: the packages of the lint, which the check needs, are installed in the run, and a change of a workflow comes through a pull request.
- Rejected: a script of the repository. The repository has no `package.json` of its own.

### A requirement with a new name takes the place of "The run of a pull request reads the repository and nothing more"

- Reason: the name says that the run reads nothing besides the repository, and the run reads a cache. A delta that renames a requirement cannot also modify it, so the delta removes the requirement and adds the new one with each of its scenarios under its name.

## What the build showed

On 2026-12-14, with the branch on `develop` 76e33f3:

- `cargo test --test repository` passed 66 tests, among them the 8 that the unit adds. The two tests of the step that puts `cargo-anneal` on the runner run its command with a `cargo` of the test on the path, which prints `cargo-anneal <release>`: with the release of the workflow the command called `anneal --version` and `anneal setup`; with another release it also called `install cargo-anneal --version 0.2.0-alpha.18 --locked`.
- A later run of the tests failed both of those tests: they ran at once and wrote their `cargo` into one folder, whose name held the id of the process and a time that both read alike. The folder holds the release in its name now, and five runs of `cargo test --test repository` passed 66 tests each.
- `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml` ended with 0, after a helper of the tests that asserted outside a test was changed to return the status. `cargo fmt --all --check` ended with 0.
- `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04` first named `.github/workflows/keep-the-tools.yml: not a workflow that the check can read`: a plain line of YAML held `: `. The line is a block now, and the check ends with 0.
- `check-scenario-ties.ts` of Home, with `--unit lower-the-cost-of-the-check`, ended with 0. The 7 ties of the removed requirement name the new requirement, with their tests, and 11 ties were written for the new scenarios.
- The run of the draft pull request #16, 49290499104, on `ubuntu-24.04`, passed in 257 s. No cache could be restored then; it built `cargo-anneal`.
- Not run: the workflow `keep-the-tools`, which starts on a push to `develop` after the merge, and a run of a pull request that restores its cache.

## Scenario review

Four requirements with sixteen scenarios were searched. The run returned 26 clauses, 7 of them not shown in full, and 3 behaviors.

Ended: 2026-12-14T12:38:25Z

Cut:

- Taken out and written again: the requirement "The run of a pull request reads the repository and nothing more" is removed, and "The run of a pull request reads the repository and the kept binary of cargo-anneal, and leaves nothing behind" holds each of its seven scenarios under its name, and the new scenario "The cache that a run reads". The tool refuses a delta that renames and modifies one requirement.
- Written: "A run builds cargo-anneal only when the binary that it restored is not of the release", with one scenario for a run whose cache holds the release and one for a run without it.
- Written: "A push to develop that changes a workflow keeps the binary of cargo-anneal", with four scenarios: its events, the release that it reads, a push that changes the release, and its permissions, secrets and actions, which one clause lists and treats alike.
- Written: "The run checks the runners and the caches of the workflows", with one scenario for the step and one for the check of the workflows as committed.
- Nothing was split.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "Besides the repository it reads one cache of GitHub", shown for caches alone | | "The cache that a run reads" now says that no other step restores a cache or downloads an artifact |
| The binary that the run restores, under the path and the release that `keep-the-tools` saves | | "The cache that a run reads" now names the path as the step of `actions/cache/save` of `keep-the-tools` writes it |
| The build when the restored binary prints another release | | The new scenario "A binary of another release" |
| `cargo install --locked` in the run of a pull request | | "A run without the cache" and "A binary of another release" name the command |
| `cargo install --locked`, `actions/cache/save` with the binary, and `ubuntu-24.04` in `keep-the-tools` | | The new scenario "The steps of the workflow that keeps the tools" |
| `keep-the-tools` saves under a path that the run of a pull request does not restore | The proposal: "The run of a pull request restores that cache" | "The cache that a run reads" names one path in both workflows |
| The step of the check of workflows sets `continue-on-error` | The requirement "The run checks the lint of the code" of the main spec: no step of the workflow holds `continue-on-error`; the requirement now says it of this step | "The step of the check of workflows" names it |

Asked:

- A cache that GitHub removed after 7 days is not saved again until a push to `develop` changes a workflow: the decision "A cache that GitHub removed is not saved again before the next change of a workflow" answers it.

Dropped:

- none

Not searched: the scenarios "A binary of another release" and "The steps of the workflow that keeps the tools", the words added to "The cache that a run reads", "A run without the cache" and "The step of the check of workflows", and the sentence on `continue-on-error`.
