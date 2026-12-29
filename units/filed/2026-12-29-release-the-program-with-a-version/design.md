# Design

## Context

- The package `spec-units` of the root `Cargo.toml` gives the version `0.1.0`. `src/main.rs` prints `spec-units` and the commit that `build.rs` reads from git, and not that version. No tag and no release is there on 2026-12-29.
- The program has no dependency beyond the standard library, and it calls `git`.
- The output of `--json` holds a `version`, which numbers the fields of that output and is 3. It is another thing than the version of the package.
- `node code-checks/scripts/check-workflows.ts` refuses a job whose runner is not one label that it can read, so a matrix of runners is refused. It takes each allowed runner with a flag `--runner` of its own.
- A program that a person downloads with a browser on macOS carries the quarantine mark and is blocked without a signature of a Developer ID. `curl` and `tar` leave no such mark: on 2026-12-29 an archive of a release on GitHub was downloaded and unpacked with them on macOS 27.2, and neither the archive nor a file of it carried `com.apple.quarantine`.
- The change touches the level Architecture of design: who owns the version, and what is there when a release stops halfway.

## Decisions

### The version is the one of `Cargo.toml`, and the change that is released raises it

- Reason: whoever raises it can say with the number whether a caller has to change something.
- Rejected: a version that counts the commits. It needs no hand, but the program would have to be told it at the build, and the number says nothing of what changed.
- Cost: a pull request into `main` that forgot the version fails, and a commit that raises it follows.

### `--version` prints the version and the commit

- The line is `spec-units <version> (<commit>)`.
- Reason: the tag of a release and what its program says then agree, and a repository that wrote a version down can compare it with the program that it has. The commit stays, because a program built from a clone between two releases has the version of the earlier one.
- Rejected: the commit alone, as before, with which a repository would have to keep the commit of each version. The version alone, which does not tell such a build from the release.
- Cost: a caller that read the commit as the second word of the line reads the version there. It has to change before it takes this version.

### A version is new only when it is higher than each released one

- Reason: a repository writes a version and a checksum down, so the files of a released version never change. With one rule for a repeated and for a lower version, the release that was made last is also the highest, and `latest` means both.
- Three numbers and nothing after them. Reason: `sort -V` puts `1.0.0-rc.1` after `1.0.0`, and no use for a version before a release was found.
- Cost: an older version gets no fix of its own. Who needs the fix takes the newest version.
- Cost: two pull requests into `main` that are open at once with one version both pass, and the release of the second fails after its merge. The failed run says so, and the next merge brings a higher version.

### A push to `main` starts the release

- Reason: `main` takes changes only through a pull request from `develop`, which a person asks for as the release. A second act to start the workflow could be forgotten, and `main` and the latest release would differ.
- Rejected: a start by hand. A push of a tag, which is that second act.

### One release is made at a time

- All runs are of one group of concurrency, and a run that goes on is not cancelled.
- Reason: a second run then looks at the tags after the first one published.
- Cost: GitHub keeps one waiting run of a group, so of three merges within the time of one release the second gets none. Its changes are in the release of the third.

### The tests are not run again

- Reason: the check of the pull request ran them on what the merge gives.
- Cost: the check runs on Linux on x64 alone, as before, so the programs for the three other systems are tried with `--version` only.

### Three jobs build, and one publishes

- One job on macOS builds both programs for macOS, and a job on each kind of Linux builds one. The job that publishes needs all of them and is the only one that may write to the repository.
- Reason: a program is run once on the system that it is for before it is published, and a build that fails leaves no release. `gh release create` with files makes a draft, adds the files and publishes it then, and GitHub makes the tag when the draft is published. This is a reading of the manual of `gh`; the first release shows it.
- Rejected: building for Linux on arm64 from x64, which needs a linker for it and cannot run what it built.
- Cost: the programs for Linux need the C library of Ubuntu 24.04 or a newer one, which the README says. The program for Intel runs under Rosetta in that job, and not on a Mac with an Intel processor.
- Rejected for now: a program for Linux that carries its C library. No computer that runs the tool was found with an older Linux.

### The workflow of the release is the one that uploads files

- The requirement that the run of a pull request saves no cache and uploads no file stays as it is, and holds for `check.yml`. The jobs of the release that build hand their archive to the job that publishes as an artifact of the run.
- The check of workflows allows `ubuntu-24.04`, `ubuntu-24.04-arm` and `macos-latest`. The workflow of pull requests and `keep-the-tools` stay on `ubuntu-24.04`.

### The names of the archives hold no version

- Reason: `releases/latest/download/<name>` of GitHub then gives the newest archive under an address that does not change, and `releases/download/v<version>/<name>` gives a fixed one. A repository writes the version and the checksum, and a person needs neither.
- Rejected: the version in the name, with which the README could not give an address of the latest release.

### Checksums and no signature

- Reason: a repository that takes a release writes the checksum into a file of its own, and a changed archive then differs from it. `SHA256SUMS` stands beside the archives, so for a person it shows a broken download and not an exchanged release.
- Rejected for now: a certificate of Apple, which only a download with a browser needs, and the README downloads with `curl`.

### A release holds no copy of the skill

- Reason: the tag of a release names the commit, and `skills/spec-units/SKILL.md` at that tag is the skill of that version. A repository that keeps a copy of the skill takes it from there.
- Rejected: the skill as a sixth file of a release, which would be a second place for one text.

### A hand that changes a released file is not held back

- The workflow never replaces a file of a release: its one step that writes makes a release, and fails where the tag is there. Someone who may write to the repository can still change or delete a release by hand.
- Reason: GitHub holds that back with a setting of the repository, and not with a file of it.
- Cost: the checksum that a repository wrote down then shows the change, and the release itself does not.

## Scenario review

Searched: 8 requirements with 22 scenarios. The run returned 42 clauses, 7 of them not shown (5 of them in part), and 6 behaviors.

A second run searched "The run checks the format of the code" alone, which the delta took in after the first: the step on the version holds a condition, and the scenario "The step runs for each pull request" of the main spec found none in the workflow. It returned 8 clauses, 2 of them not shown (1 of them in part), and no behavior.

Ended: 2026-12-29T08:01:40Z

Ended: 2026-12-29T08:15:52Z

Cut:

- `releases`: nothing was cut. The delta makes the new spec with the requirements of the one of screen-renderer, in the wording of this repository, which holds no word of obligation in capitals.
- `output`: nothing was cut. The requirement on `--version` is removed and added under a new name, with one scenario for a build from a clone and one for a build that is told no commit.
- `repository`, "The run checks the runners and the caches of the workflows": the two scenarios of the main spec stay under their names. Written: "The runners of the two workflows that release nothing" and "The runners of the release", one for each of the two sentences on runners that the requirement holds now.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "A push to `main` starts" the workflow, for a push that a filter of paths leaves out | | "What starts the workflow" says that the event names no path |
| "For a version that is not new it fails", for a step or a job with `continue-on-error` | | "What waits for the look" |
| "changes no release and no tag", for a job that publishes after a failure | | "What waits for the look": no job holds a condition |
| "and fails when it fails", of the step of the check | | "The step of the check" |
| A release that is built with another Rust than the checked one, or without the lock file | "Each program is built with `cargo build --release --locked`, by the release of Rust that the workflow of pull requests names": the spec `repository` has the repository build from its lock file and the check name one release of each tool | "The build of each program" |
| "the archive of the latest release", for commands that name one version | | "What the section says" |
| "on Linux it needs the C library of Ubuntu 24.04 or a newer one" | | "What the section says" |
| The readme goes on saying that `--version` prints the commit | "The readme says of `--version` what it prints", as the proposal lists the sentence among what changes | "The readme on the line" |
| The readme gives no address for the version that a repository wrote down | "says how the address of one version is written", as the proposal has a repository write a version down | "What the section says" |
| "before any tool of the tests is put there", of the step that checks the format | | "The tools of the tests after the format" |

Asked:

- None.

Dropped:

- A waiting run that a third push replaces, whose version is never released. The requirement "Only a new version is released" says so now, as the decision "One release is made at a time" bears that cost.
- A file of a release that someone replaces by hand, or a release that is deleted and made again. The proposal now speaks of the workflow, and the decision "A hand that changes a released file is not held back" says why.
- A pull request whose base is changed to `main` after its check ran. The requirement "A pull request into main brings a new version" says when it is looked at.
- Two pull requests into `main` with one version that both passed. The run of the release of the second fails, as "Only a new version is released" says, and the cost stands under the decision on new versions.
- "for each pull request", of the step that checks the format, for a run that an earlier step ends: the step on the version stands before it and fails a pull request into `main` whose version is not new. The run fails all the same, and the format is checked in the run after the version was raised. The sentence stays as the main spec has it.

Not searched: what this section names as added, the three sentences that it names as dropped, and the removed requirement of `output`.
