# repository

## Purpose

The repository of the tool is open to anyone and keeps its own specs with the tool, so that the tool is used on itself before it is used elsewhere.

## Requirements

### Requirement: The repository is offered under two licences

The repository holds the files `LICENSE-MIT` and `LICENSE-APACHE`, and its `Cargo.toml` gives the licence as `MIT OR Apache-2.0`.

#### Scenario: The licences are read

- **WHEN** the two licence files and `Cargo.toml` are read
- **THEN** one file is the MIT licence, the other is the Apache licence of version 2.0, and `Cargo.toml` holds `license = "MIT OR Apache-2.0"`

### Requirement: The repository keeps its own specs with the tool

The specs of the tool are in `specs/` of the repository, in the form the tool reads, and each change to them is a unit. `spec-units check` at the root of the repository ends with 0.

#### Scenario: The tool checks its own repository

- **WHEN** `spec-units check` runs at the root of the repository
- **THEN** it ends with 0

### Requirement: The specs of the repository are in plain wording

No spec of the repository holds either of the two words of obligation that standards use in capitals, in capitals or not. The test of the repository names the two words.

#### Scenario: The specs are read for the two words

- **WHEN** each word of each file `specs/<name>/spec.md` is compared with the two words that the test names
- **THEN** neither is found

### Requirement: The repository builds from its lock file

`cargo build --release --locked` builds the binary from a clone. The binary depends on no crate beyond `apply-core` of the repository; the tests alone use a crate from outside.

#### Scenario: A clone is built

- **WHEN** `cargo build --release --locked` runs in a clone
- **THEN** it ends with 0 and leaves the binary `target/release/spec-units`

#### Scenario: The dependencies are read

- **WHEN** the section of dependencies of `Cargo.toml` is read
- **THEN** it names `apply-core` and no other crate

### Requirement: The source holds no comment

The Rust, Lean and Quint files of the repository hold no comment. A name says what a thing is for.

#### Scenario: The source is searched for comments

- **WHEN** the Rust, Lean and Quint files are searched for lines that begin a comment
- **THEN** none is found

### Requirement: Each pull request is built, checked and tested

The workflow `.github/workflows/check.yml` runs for each pull request, when it is opened and when its branch gets a commit, on a runner of Linux on x86-64. It takes the commit that merges the pull request into its base branch, so that the run says what the base branch would hold after the merge. It runs `cargo build --release --locked`, then `check` of the binary it built at the root of the repository, then `cargo test --workspace`. The run fails when one of the three ends with a number other than 0.

#### Scenario: A pull request is opened or gets a commit

- **WHEN** a pull request is opened, or a commit is pushed to the branch of an open one
- **THEN** the workflow `.github/workflows/check.yml` runs on Linux on x86-64

#### Scenario: The commit that the run takes

- **WHEN** the base branch got a commit after the branch of the pull request left it
- **THEN** the run builds and tests the commit that merges the pull request into the base branch, and not the last commit of the branch of the pull request alone

#### Scenario: The commands of the run

- **WHEN** the steps of the workflow are read
- **THEN** they run `cargo build --release --locked`, then `target/release/spec-units check` at the root of the repository, then `cargo test --workspace`, in that order

#### Scenario: The three commands end with 0

- **WHEN** the build, the check and the tests each end with 0
- **THEN** the run succeeds

#### Scenario: A command ends with another number

- **WHEN** the build, the check or the tests end with a number other than 0
- **THEN** the run fails

### Requirement: The run leaves no test out

The command of the workflow that runs the tests names no test, no package and no filter. Before it runs, the workflow puts on the runner the tools that the tests call: `quint`, Java, and `cargo-anneal` with its toolchain.

#### Scenario: The command that runs the tests

- **WHEN** the command of the workflow that runs the tests is read
- **THEN** it is `cargo test --workspace`, with no word after it

#### Scenario: The tools before the tests

- **WHEN** the step that runs the tests starts
- **THEN** `quint`, `java` and `cargo anneal` each run on the runner, and the toolchain of anneal is installed

#### Scenario: The tests of the replay, of the model and of the proof

- **WHEN** the workflow runs the tests
- **THEN** the tests of `tests/commands/life.rs`, `tests/model.rs` and `tests/proof.rs` run, and the run reports no test as ignored or filtered out

### Requirement: The workflow names the release of each tool

The workflow names one release of Rust, of Node, of pnpm, of `quint`, of Java and of `cargo-anneal`, each by its whole number and not by a line of releases such as `stable` or `21`, and puts that release on the runner. The releases of Node and of pnpm are those that the workflow names, whether or not `package.json` of `code-checks` names the same. The release of `cargo-anneal` is the one that the readme names, and the toolchain of anneal is the one that this release fetches, so the workflow names no release for it.

#### Scenario: The releases of the tools

- **WHEN** the workflow is read
- **THEN** it names one release of Rust, of Node, of pnpm, of `quint`, of Java and of `cargo-anneal`, each by its whole number

#### Scenario: A line of releases

- **WHEN** the workflow is searched for a tool named by a line of releases, such as `stable`, `latest` or a number without its last part
- **THEN** none is found

#### Scenario: The releases on the runner

- **WHEN** Rust, Node, pnpm, `quint`, Java and `cargo-anneal` each print their release on the runner
- **THEN** each is the release that the workflow names

#### Scenario: The release of anneal in the readme and in the workflow

- **WHEN** the release of `cargo-anneal` that the workflow installs is compared with the one that the readme names
- **THEN** the two are the same

#### Scenario: The toolchain of anneal

- **WHEN** the step of the workflow that fetches the toolchain of anneal is read
- **THEN** it runs `cargo anneal setup` and names no release

### Requirement: The repository gives the form of the body of a pull request

The file `.github/pull_request_template.md` holds the form of the body of a pull request: the sections Summary, Merge danger, Before merging, Accepted, Verification, After merge and Rollback, in that order. Under each heading a line in angle brackets says what the section holds: Summary, what changes and why; Merge danger, whether the change can be undone and how far a fault of it reaches; Before merging, what is done before the merge; Accepted, the limits that the change accepts; Verification, each command that was run with its result, and what was not verified; After merge, what to check after the merge; Rollback, how the change is taken back. The lines of Before merging, Accepted and Rollback say when the section is removed.

#### Scenario: The form is read

- **WHEN** `.github/pull_request_template.md` is read
- **THEN** it holds the seven headings in that order, each with a line in angle brackets under it

#### Scenario: What each line asks for

- **WHEN** the lines in angle brackets are read
- **THEN** each asks for what the requirement gives for its section

#### Scenario: A section that a body may leave out

- **WHEN** the lines under Before merging, Accepted and Rollback are read
- **THEN** each says when the section is removed, and the lines under the other four headings do not

### Requirement: The readme names the command that fetches the toolchain of anneal

The paragraph of the section Testing of the readme that names `cargo anneal verify` names `cargo anneal setup` as the command that fetches the toolchain of anneal, and says that the tests of the proof fail without that toolchain. A step of the workflow runs that command before the tests.

#### Scenario: The paragraph on the test of the proof

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it names `cargo anneal setup` as the command that fetches the toolchain of anneal

#### Scenario: A computer without the toolchain

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the tests of the proof fail without the toolchain of anneal

#### Scenario: The command in the readme and in the workflow

- **WHEN** the steps of the workflow that come before the tests are searched for the command that the readme names
- **THEN** one of them runs it

### Requirement: The readme names no command that installs a tool of the tests

The readme holds no command that installs `quint`, Java or `cargo-anneal`, the tools that the tests call.

#### Scenario: The readme is searched for a command that installs a tool

- **WHEN** the readme is searched for a command that installs `quint`, Java or `cargo-anneal`
- **THEN** none is found

### Requirement: The run checks the format of the code

The workflow runs `cargo fmt --all --check` for each pull request, with the rustfmt of the release of Rust that the workflow names. The step holds no condition, and it is the step right after the one that puts Rust on the runner, before any tool of the tests is put there. The run fails when the command ends with a number other than 0, which it does when a Rust file of the workspace is not in the format that `cargo fmt --all` gives.

#### Scenario: The command that checks the format

- **WHEN** the steps of the workflow are read
- **THEN** one of them runs `cargo fmt --all --check`, with no word after it

#### Scenario: The step runs for each pull request

- **WHEN** the workflow is searched for a condition on a step
- **THEN** the one step that holds a condition is the step that fails when the version is not new, so the step that checks the format holds none

#### Scenario: The rustfmt of the release

- **WHEN** the step of the workflow that puts Rust on the runner is read
- **THEN** it installs the component `rustfmt` with the release of Rust that the workflow names

#### Scenario: No file names another toolchain

- **WHEN** the repository is searched for a file named `rust-toolchain.toml` or `rust-toolchain`
- **THEN** none is found, so the step runs the rustfmt that the step before it installed

#### Scenario: The place of the step

- **WHEN** the steps of the workflow are read in their order
- **THEN** the step that checks the format is the next step after the one that puts Rust on the runner

#### Scenario: The tools of the tests after the format

- **WHEN** the steps of the workflow are read in their order
- **THEN** each step that puts `quint`, Java or `cargo-anneal` on the runner comes after the step that checks the format

#### Scenario: Every file is in the format

- **WHEN** every Rust file of the workspace is in the format that `cargo fmt --all` gives
- **THEN** the command ends with 0 and the run goes on to the next step

#### Scenario: A file is not in the format

- **WHEN** a Rust file of the workspace differs from what `cargo fmt --all` gives for it
- **THEN** the command ends with a number other than 0 and the run fails

### Requirement: The repository gives rustfmt no settings

The repository holds no file of settings for rustfmt, and no Rust file of the workspace holds an attribute of rustfmt, so the format of the code is the one that rustfmt gives without settings.

#### Scenario: The repository is searched for settings of rustfmt

- **WHEN** the repository is searched for a file named `rustfmt.toml` or `.rustfmt.toml`
- **THEN** none is found

#### Scenario: The code is searched for an attribute of rustfmt

- **WHEN** the Rust files of the workspace are searched for an attribute that names `rustfmt`, such as one that tells it to skip an item
- **THEN** none is found

### Requirement: The repository takes the lint of Rust from code-checks

The repository holds the repository `Pleand-inc/code-checks` as a git submodule in the folder `code-checks`. `.gitmodules` names the branch `main` for it, and the commit that the repository names for the submodule is one that this branch holds. The lint of Rust is the script `scripts/lint-rust.ts` of that submodule, at that commit: Clippy with the levels and the settings of `code-checks`, and its check of the text of each Rust file.

#### Scenario: The submodule is read

- **WHEN** the file `.gitmodules` is read
- **THEN** it names one submodule, in the folder `code-checks`, at the address `https://github.com/Pleand-inc/code-checks.git`, with the branch `main`

#### Scenario: The folder of the lint

- **WHEN** the entry of `code-checks` in the index of git is read
- **THEN** it is the commit of a submodule, and the repository holds no file of its own under `code-checks`

#### Scenario: The commit of the submodule

- **WHEN** the commit that the repository names for the submodule is looked for in the branch `main` of `code-checks`
- **THEN** the branch holds it

#### Scenario: The script of the lint

- **WHEN** the command of the workflow that checks the lint is read
- **THEN** it runs the file `scripts/lint-rust.ts` of the folder `code-checks`

### Requirement: The run checks the lint of the code

The workflow runs `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml` for each pull request, at the root of the repository: the step names no folder of its own. The step holds no condition, and it comes after the step that puts Node on the runner and before any tool of the tests is put there. The run fails when the command ends with a number other than 0, which it does when Clippy reports a finding in a crate of the workspace, the crate `apply-core` and the files of tests included, or when the text check finds a form that it refuses in a Rust file of the repository.

#### Scenario: The command that checks the lint

- **WHEN** the steps of the workflow are read
- **THEN** one of them runs `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml`, with no word after it

#### Scenario: The folder of the step of the lint

- **WHEN** the step that checks the lint is read
- **THEN** it names no folder to run in

#### Scenario: The step of the lint runs for each pull request

- **WHEN** the step that checks the lint is read
- **THEN** it holds no condition, and no step of the workflow holds `continue-on-error`

#### Scenario: The place of the step of the lint

- **WHEN** the order of the steps of the workflow is read
- **THEN** the step that checks the lint comes after the step that puts Node on the runner, and before each step that puts `quint`, Java or `cargo-anneal` there

#### Scenario: The code passes the lint

- **WHEN** the command runs on the code of the repository
- **THEN** it prints no finding and ends with 0

#### Scenario: Clippy reports a finding in the source

- **WHEN** a function of `src/` reads an element of a list by an index, and the command runs
- **THEN** it names the place and ends with 1

#### Scenario: Clippy reports a finding in the core

- **WHEN** a function of `apply-core` takes four arguments, and the command runs
- **THEN** it names the place and ends with 1

#### Scenario: Clippy reports a finding in a file of tests

- **WHEN** a function of a file under `tests/` takes four arguments, and the command runs
- **THEN** it names the place and ends with 1

#### Scenario: The text check finds a form that it refuses

- **WHEN** a Rust file holds an attribute `allow` on a function, and the command runs
- **THEN** it names the file with its line and ends with 1

### Requirement: The run puts on the runner what the lint needs

Before the step that checks the lint, the workflow checks the submodule `code-checks` out with the repository, installs the component `clippy` with the release of Rust that the workflow names, puts pnpm on the runner, and installs the packages of `code-checks` with `pnpm install --frozen-lockfile --ignore-scripts`, run in the folder `code-checks`.

#### Scenario: The checkout takes the submodule in

- **WHEN** the step that checks the repository out is read
- **THEN** it checks the submodules out too, and it comes before the step that checks the lint

#### Scenario: The Clippy of the release

- **WHEN** the step that puts Rust on the runner is read
- **THEN** it installs the component `clippy` with the release of Rust that the workflow names, and it comes before the step that checks the lint

#### Scenario: The packages of the lint

- **WHEN** the steps before the step that checks the lint are read
- **THEN** one of them runs `pnpm install --frozen-lockfile --ignore-scripts` in the folder `code-checks`, after pnpm is put on the runner

### Requirement: The run stops at a lock file that does not fit before the lint

The workflow runs `cargo fetch --locked` in a step before the step that checks the lint. The lint runs Clippy without `--locked`, and Clippy writes a lock file that fits `Cargo.toml` in place of one that does not; the build of the run, which takes the lock file as it is, would then pass on a lock file that the pull request does not hold. The step holds no condition, and the run fails when the command ends with a number other than 0.

#### Scenario: The step before the lint

- **WHEN** the order of the steps of the workflow is read
- **THEN** a step that runs `cargo fetch --locked` comes before the step that checks the lint, and it holds no condition

#### Scenario: A lock file that does not fit

- **WHEN** `Cargo.toml` names a crate that `Cargo.lock` does not hold, and `cargo fetch --locked` runs
- **THEN** it changes no file and ends with a number other than 0

#### Scenario: A lock file that fits

- **WHEN** `cargo fetch --locked` runs on the repository as it is
- **THEN** it ends with 0

### Requirement: The readme says how the lint is run

The readme names the command of the lint as the workflow runs it, and says what the command needs on a computer: the submodule `code-checks` checked out, Node and pnpm of the releases that the workflow names, and the packages of `code-checks` installed, with the command that checks the submodule out and the command that installs the packages.

#### Scenario: The readme is read for the lint

- **WHEN** a reader opens the part of the readme on the lint
- **THEN** it names `git submodule update --init`, `pnpm install --frozen-lockfile --ignore-scripts` as run in `code-checks`, and the command of the lint, and says that the command needs Node and pnpm

#### Scenario: The command of the lint in the readme and in the workflow

- **WHEN** the command of the lint in the readme is compared with the one that the workflow runs
- **THEN** the two are the same

#### Scenario: The releases of Node and of pnpm in the readme and in the workflow

- **WHEN** the releases of Node and of pnpm that the part of the readme on the lint names are compared with those that the workflow names
- **THEN** each is the same

### Requirement: The tests of the commands are one test binary

The tests that run the commands of the binary, with the helpers that they share, are modules of one test binary, `tests/commands/main.rs`: the tests of `start`, of `check`, of `apply`, of `rebase`, of `find`, of the output in JSON and of the replay of the model. No other file of `tests/` takes a module of those helpers in.

#### Scenario: The files of the tests

- **WHEN** the Rust files directly in `tests/` are listed
- **THEN** they are `model.rs`, `proof.rs` and `repository.rs`

#### Scenario: The modules of the test binary

- **WHEN** `tests/commands/main.rs` is read
- **THEN** it names the modules of the tests of `start`, of `check`, of `apply`, of `rebase`, of `find`, of the output in JSON and of the replay of the model, and the module of the helpers

#### Scenario: The helpers have one binary

- **WHEN** the files of `tests/` outside `tests/commands` are searched for a module of the helpers
- **THEN** none is found

### Requirement: The readme says where the toolchain of anneal runs

The paragraph of the section Testing of the readme that names `cargo anneal verify` says that the toolchain of anneal is built for x86-64 Linux with glibc alone, that on another computer `cargo anneal setup` fetches nothing and the tests that run `cargo anneal verify` fail, and that the check of a pull request runs those tests. The readme names no container, no emulator and no virtual machine to run the proof on.

#### Scenario: The computer that the toolchain is built for

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the toolchain of anneal is built for x86-64 Linux with glibc alone

#### Scenario: The setup on another computer

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that `cargo anneal setup` fetches nothing on another computer

#### Scenario: The tests on another computer

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the tests that run `cargo anneal verify` fail on another computer

#### Scenario: The check of a pull request

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the check of a pull request runs the tests that run `cargo anneal verify`

#### Scenario: The readme is searched for a way to run the proof on another computer

- **WHEN** the readme is searched for a container, an emulator or a virtual machine
- **THEN** none is found

### Requirement: The run of a pull request reads the repository and the kept binary of cargo-anneal, and leaves nothing behind

The workflow of pull requests starts on the event `pull_request` and on no other. It gives the token of the run the permission to read the contents of the repository and no other permission, and it uses no secret. It names each action that it uses by the whole hash of a commit. Besides the repository it reads one cache of GitHub, the binary of `cargo-anneal` that the workflow `keep-the-tools` saved under the key `cargo-anneal-<release>`, with the release that the workflow of pull requests names. It saves no cache and uploads no file, so a run leaves nothing behind but its log.

#### Scenario: A pull request from a fork

- **WHEN** a pull request from a fork starts the workflow
- **THEN** the token of the run reads the contents of the repository and writes nothing

#### Scenario: A pull request from a branch of the repository

- **WHEN** a pull request from a branch of the repository starts the workflow
- **THEN** the token of the run reads the contents of the repository and writes nothing

#### Scenario: The permissions of the workflow

- **WHEN** the permissions that the workflow gives are read
- **THEN** the permission to read contents is the only one

#### Scenario: The events of the workflow

- **WHEN** the events that start the workflow are read
- **THEN** `pull_request` is the only one

#### Scenario: The secrets of the workflow

- **WHEN** the workflow is searched for a secret
- **THEN** none is found

#### Scenario: The actions of the workflow

- **WHEN** each line of the workflow that uses an action is read
- **THEN** it names the action by a hash of 40 characters, and by no tag and no branch

#### Scenario: What a run leaves behind

- **WHEN** the workflow is searched for a step that saves a cache or uploads a file
- **THEN** none is found

#### Scenario: The cache that a run reads

- **WHEN** the workflow is searched for a step that restores a cache
- **THEN** one step uses `actions/cache/restore`, with the path of the binary of `cargo-anneal` alone, written as the step of `actions/cache/save` of `keep-the-tools` writes it, and the key `cargo-anneal-${{ env.ANNEAL_RELEASE }}`; no other step restores a cache or downloads an artifact; and the step comes before the step that puts `cargo-anneal` on the runner

### Requirement: A run builds cargo-anneal only when the binary that it restored is not of the release

The step of the workflow of pull requests that puts `cargo-anneal` on the runner builds it with `cargo install --locked` when `cargo anneal --version` does not print the release that the workflow names, and builds nothing when it does. In both cases the step then runs `cargo anneal setup`.

#### Scenario: A run whose cache holds the release

- **WHEN** a pull request into `develop` starts the workflow after `keep-the-tools` saved the binary of the release that the workflow names
- **THEN** the log of the step that puts `cargo-anneal` on the runner holds no line `Installing cargo-anneal`, and the step that checks each release passes

#### Scenario: A run without the cache

- **WHEN** the workflow runs, and no cache of the key `cargo-anneal-<release>` can be restored, such as on a pull request into `main` or before `keep-the-tools` has run
- **THEN** the step runs `cargo install cargo-anneal --version "$ANNEAL_RELEASE" --locked`, and the step that checks each release passes

#### Scenario: A binary of another release

- **WHEN** the command of the step that puts `cargo-anneal` on the runner is run with a `cargo-anneal` on the path that prints another release than `ANNEAL_RELEASE`
- **THEN** it runs `cargo install cargo-anneal --version "$ANNEAL_RELEASE" --locked`, and then `cargo anneal setup`

### Requirement: A push to develop that changes a workflow keeps the binary of cargo-anneal

The workflow `.github/workflows/keep-the-tools.yml` starts on a push to `develop` that changes `.github/workflows/check.yml` or `.github/workflows/keep-the-tools.yml`, and on no other event. It reads the release of `cargo-anneal` from `.github/workflows/check.yml`, builds it with `cargo install --locked`, and saves the binary with `actions/cache/save` under the key `cargo-anneal-<release>`. It runs on `ubuntu-24.04`, gives the token the permission to read contents and no other, uses no secret and names each action by the whole hash of a commit.

#### Scenario: The events of the workflow that keeps the tools

- **WHEN** the events of `.github/workflows/keep-the-tools.yml` are read
- **THEN** `push` is the only one, on the branch `develop` alone and the paths `.github/workflows/check.yml` and `.github/workflows/keep-the-tools.yml` alone

#### Scenario: The release that it builds

- **WHEN** the workflow that keeps the tools is read beside `.github/workflows/check.yml`
- **THEN** it names no release of `cargo-anneal` of its own, and the release that it builds and puts in the key is the one that `.github/workflows/check.yml` names

#### Scenario: A push that changes the release

- **WHEN** a pull request that changes the release of `cargo-anneal` in `.github/workflows/check.yml` is merged into `develop`
- **THEN** the workflow that keeps the tools runs on that push, and `gh cache list` shows a cache of the key `cargo-anneal-<the new release>` on `refs/heads/develop`

#### Scenario: The permissions, the secrets and the actions of the workflow that keeps the tools

- **WHEN** the workflow that keeps the tools is read
- **THEN** it gives the permission to read contents alone, names no secret, and names each action by a hash of 40 characters

#### Scenario: The steps of the workflow that keeps the tools

- **WHEN** the job of the workflow that keeps the tools is read
- **THEN** it sets `runs-on: ubuntu-24.04`, one step runs `cargo install cargo-anneal --version` with the release that it read and `--locked`, and its last step uses `actions/cache/save` with the path of the binary of `cargo-anneal` alone and the key `cargo-anneal-<release>`

### Requirement: The run checks the runners and the caches of the workflows

The workflow of pull requests runs `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` at the root of the repository, after the step that installs the packages of the lint. The step holds no condition and no `continue-on-error`, so a fault that the check names fails the run. The workflow of pull requests and the workflow `keep-the-tools` run each job on `ubuntu-24.04`. The workflow of the release runs each job on one of the three runners.

#### Scenario: The step of the check of workflows

- **WHEN** the steps of the workflow of pull requests are read
- **THEN** one step runs `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` with no other word, names no folder of its own, holds no condition and no `continue-on-error`, and comes after the step that installs the packages of the lint

#### Scenario: The workflows as committed

- **WHEN** `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` is run at the root of the repository after the packages of the lint are installed
- **THEN** it prints nothing and ends with 0

#### Scenario: The runners of the two workflows that release nothing

- **WHEN** each line `runs-on` of `.github/workflows/check.yml` and of `.github/workflows/keep-the-tools.yml` is read
- **THEN** each names `ubuntu-24.04`

#### Scenario: The runners of the release

- **WHEN** each line `runs-on` of `.github/workflows/release.yml` is read
- **THEN** the job that builds for macOS names `macos-latest`, the job that builds for Linux on arm64 names `ubuntu-24.04-arm`, and each other job names `ubuntu-24.04`

### Requirement: The readme says when a unit gets a new base

The section Commands of the readme lists `spec-units rebase [<name>] --onto <commit>` with the other commands. It says that the command writes a new commit into `base`, that it is run after a delta was written again on a requirement that the base branch changed, that the commit is one of the base branch, and which commits it refuses.

#### Scenario: The section on the commands is read

- **WHEN** the section Commands of the readme is read
- **THEN** its list of commands holds `spec-units rebase [<name>] --onto <commit>`
- **AND** its text says that the command writes a new commit into `base`, that the delta is written again on the changed requirement before it, that the commit is one of the base branch, and that it refuses a revision that names no commit, a commit that is not reachable from `HEAD` and a commit that holds the folder of the unit

### Requirement: The readme says where a finding goes

The section Places of the readme names `findings/<spec>/<requirement>.md` as the place of a finding. The section Commands lists `spec-units find <spec> <requirement> --kind <broken|waiting> --seen <text>` with the other commands. It says what each kind is for, that a second sighting goes into the same file, that the command needs no open unit, that `apply` refuses a unit that modifies, removes or renames a requirement with a sighting of the kind `broken`, and that `check` fails a sighting of that kind that was removed since the commit in `base` while no delta names its requirement. It says that the last line of `check` counts the requirements that are broken and those that wait, and that a count is no problem. It says that a thing met during a unit is written as a finding and not into a list outside the repository. The readme shows a finding in its form.

#### Scenario: The places are read for the finding

- **WHEN** the table of the section Places of the readme is read
- **THEN** it holds `findings/<spec>/<requirement>.md` with what the file holds

#### Scenario: The commands are read for find

- **WHEN** the section Commands of the readme is read
- **THEN** its list of commands holds `spec-units find <spec> <requirement> --kind <broken|waiting> --seen <text>`
- **AND** its text says what each kind is for, that a second sighting goes into the same file, that no open unit is needed, which unit `apply` refuses, which removal `check` fails, what the last line of `check` counts and that a count is no problem, and that a thing met during a unit is written as a finding and not into a list outside the repository

#### Scenario: The form of a finding is shown

- **WHEN** the readme is searched for a block that shows a finding
- **THEN** the block holds a title, a sighting of the kind `broken` and one of the kind `waiting`, and the tool reads it as a finding
