# Design

## Decisions

### One job on Linux on x86-64 runs the build, the check and the tests in that order

- Reason: the proof of `apply-core` has passed on Linux on x86-64 and on no other system, so that system is the one on which every test is known to pass. The check runs the binary that the build of the same job made, so the specs of the repository are read by the tool of that commit.
- Rejected: a runner of macOS, where the proof has not run; a job for each of several systems, each of which would need the toolchain of anneal.
- Cost: a fault that shows on another system only is not found by the run.

### The run takes the commit that merges the pull request into its base branch

- Reason: a change reaches `develop` and `main` through a pull request, so what a run has to say is what the base branch would hold after the merge. A unit whose delta no longer fits a main spec that the base branch changed fails `check` on that commit, before the merge and not after it.
- Rejected: the last commit of the branch alone, which passes while the base branch has moved under it.
- Cost: GitHub starts no run for a pull request that cannot be merged without a conflict.

### The run leaves no test out

- Reason: the readme says what is proven and that every state of the model is searched. The tests of `tests/proof.rs`, `tests/model.rs` and `tests/life.rs` are what checks those sentences, and they are the tests that a computer without `cargo-anneal`, Java or `quint` leaves out.
- Rejected: a run without the four tests of the proof, which leaves "What is proven" unchecked on a pull request; a run of the tests that call `git` alone.
- Cost: each run puts `quint`, Java, `cargo-anneal` and the toolchain of anneal on the runner. How long that takes is not known before the first run.

### The workflow names one release of Rust and of each tool

- Reason: a run that passes on a commit passes on that commit later, since the tools do not move under it. A name such as `stable` or `21` moves, so each release is named by its whole number: Rust 1.100.1, `quint` 0.35.0 with Node 26.15.0, which runs it, Java 21.0.13+9 of Temurin, and `cargo-anneal` 0.2.0-alpha.18, the release that the readme names. A step of the run fails when a tool on the runner is not at its release. `cargo anneal setup` fetches the toolchain that its release of `cargo-anneal` fixes, so the toolchain has no number of its own in the workflow.
- Rejected: Java and Rust as the runner holds them, which change when the image of the runner does.
- Cost: the release of `cargo-anneal` is written in the readme and in the workflow, and a test holds the two together. A release is raised by hand.

### The run reads the repository and leaves nothing behind but its log

- Reason: the repository is open to anyone, and a pull request from a fork runs the code of its author on the runner. On the event `pull_request` GitHub gives such a run a token that cannot write and passes it no secret; the permission in the file says the same for a pull request from a branch of the repository. An action named by a tag can change after it was read, and one named by a hash cannot. A cache that one run saves is read by a later run, so a run of a pull request saves none.
- Rejected: the event `pull_request_target`, which runs with the token and the secrets of the repository; a cache of the build or of the tools, which a run of a fork could fill.
- Cost: an action is raised to a new hash by hand, and each run fetches and builds everything again.

### The run is not a condition of a merge

- Reason: the first run of the workflow is the pull request of this unit. Until runs have been seen, it is not known how often one fails for a cause outside the change, such as a download that fails, and a condition that fails so would hold every merge.
- Cost: a pull request whose run failed can be merged.

### The form of the body holds seven sections and none for a screen

- Reason: the bodies of the four merged pull requests of the repository hold these sections, and a form in `.github/` is what GitHub puts into a new pull request, so an author from outside starts from it.
- Rejected: a section on how a screen differs from its mockup, since the tool draws no screen.

## What depends on what

The workflow fetches from the registry of npm, from crates.io and from the releases that `quint` and `cargo anneal setup` read. When one of them does not answer, the run fails and is started again by hand; a run keeps nothing for the next one.

## What is not tried

No run of the workflow has been made. `cargo anneal setup` and the first `quint verify` each fetch from the network, and neither has been run on a runner. The pull request of this unit is the first run.

## Scenario review

One run searched 5 requirements and 14 scenarios. It returned 18 clauses, 7 of them not shown or shown in part, and 5 behaviors.

Ended: 2026-12-12T21:43:36Z

Cut:

- The requirement "The run leaves no test out" was split: it stated that no test is left out and that each tool has a named version. The second became the requirement "The workflow names the version of each tool", with the scenarios "The versions of the tools" and "The release of anneal in the readme and in the workflow".
- The scenario "The command that runs the tests" was written under "The run leaves no test out": the clause on a command that names no test, no package and no filter had no scenario that reads the command.
- The scenario "A pull request from a branch of the repository" was written under "The run of a pull request reads the repository and nothing more": the permission in the file had a scenario for a fork only.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The path of the workflow | | "A pull request is opened or gets a commit" names the file |
| The three commands as they are written, and their order | | "The commands of the run" |
| The run builds the last commit of the branch alone | The proposal: "A change reaches `develop` and `main` through a pull request"; the requirement now says which commit the run takes | "The commit that the run takes" |
| The tools on the runner before the tests | | "The tools before the tests" |
| The tool on the runner is at the named release | | "The releases on the runner" |
| The toolchain of anneal comes at a version that the workflow does not name | The proposal: "each at one release that it names, and the toolchain of anneal that this release of `cargo-anneal` fetches"; the requirement says the same | "The releases of the tools", "The release of anneal in the readme and in the workflow" |
| Java named as `21`, or Rust as `stable` | The proposal: "each at one release that it names"; the requirement now says "by its whole number" | "A line of releases" |
| Another permission than reading contents | | "The permissions of the workflow" |
| A run saves a cache or uploads a file | The proposal: "reads the repository and leaves nothing behind but its log"; the requirement now says the same | "What a run leaves behind" |
| The line in angle brackets says what the section holds | | "What each line asks for", and the requirement gives what each line asks for |

Asked:

- none

Dropped:

- The line of Verification asks for the result of the author's own computer and does not point to the run of the workflow: the requirement allows it, since the line asks for each command that was run with its result, whoever ran it.

Not searched: the scenarios and the sentences that the rows of Added wrote, and the requirement "The workflow names the release of each tool" under its new name.
