# Check each pull request

## Why

A change reaches `develop` and `main` through a pull request, and nothing runs when one is opened. Its author runs the build and the tests on a computer of their own and writes the result into the body. The tests call `quint`, Java and `cargo-anneal`, so a computer without one of them leaves tests out: the second pull request of the repository was verified without the four tests of the proof. The repository is open to anyone, and an author from outside has no place that says what the body of a pull request holds.

## What changes

- A workflow runs for each pull request on a runner of Linux on x86-64, on the commit that merges it into its base branch: the build from the lock file, `spec-units check` at the root, and every test of the workspace.
- The workflow puts `quint`, Java and `cargo-anneal` on the runner, each at one release that it names, and the toolchain of anneal that this release of `cargo-anneal` fetches.
- The run of a pull request reads the repository and leaves nothing behind but its log, so that a pull request from a fork can start it.
- The repository holds the form of the body of a pull request.

## What stays out

- The run is not made a condition of a merge. The rules of the branches stay as they are.
- Nothing runs on a push to `develop` or `main`, or at a set time.
- No other system than Linux on x86-64 is run.
- The repository gets no guide for contributors, no file on reporting a weakness, no code of conduct and no form for issues.
