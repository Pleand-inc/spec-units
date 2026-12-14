# Spec Delta

## ADDED Requirements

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

The workflow of pull requests runs `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04` at the root of the repository, after the step that installs the packages of the lint. The step holds no condition and no `continue-on-error`, so a fault that the check names fails the run. The two workflows of the repository run each job on `ubuntu-24.04`.

#### Scenario: The step of the check of workflows

- **WHEN** the steps of the workflow of pull requests are read
- **THEN** one step runs `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04` with no other word, names no folder of its own, holds no condition and no `continue-on-error`, and comes after the step that installs the packages of the lint

#### Scenario: The workflows as committed

- **WHEN** `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04` is run at the root of the repository after the packages of the lint are installed
- **THEN** it prints nothing and ends with 0

## REMOVED Requirements

### Requirement: The run of a pull request reads the repository and nothing more

**Reason**: The run reads the binary of `cargo-anneal` that a push to `develop` kept, so it reads a cache besides the repository.

**Migration**: "The run of a pull request reads the repository and the kept binary of cargo-anneal, and leaves nothing behind" holds each of its scenarios under its name, and the cache that a run reads.
