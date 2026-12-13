## ADDED Requirements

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

The tests that run the commands of the binary, with the helpers that they share, are modules of one test binary, `tests/commands/main.rs`: the tests of `start`, of `check`, of `apply`, of the output in JSON and of the replay of the model. No other file of `tests/` takes a module of those helpers in.

#### Scenario: The files of the tests

- **WHEN** the Rust files directly in `tests/` are listed
- **THEN** they are `model.rs`, `proof.rs` and `repository.rs`

#### Scenario: The modules of the test binary

- **WHEN** `tests/commands/main.rs` is read
- **THEN** it names the modules of the tests of `start`, of `check`, of `apply`, of the output in JSON and of the replay of the model, and the module of the helpers

#### Scenario: The helpers have one binary

- **WHEN** the files of `tests/` outside `tests/commands` are searched for a module of the helpers
- **THEN** none is found

## MODIFIED Requirements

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
