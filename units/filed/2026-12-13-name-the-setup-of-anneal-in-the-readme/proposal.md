# Name the setup of anneal in the readme

## Why

The readme tells a reader to run `cargo test --workspace` and says that the tests call `cargo-anneal`. It does not say that `cargo-anneal` verifies with a toolchain of its own, which `cargo anneal setup` fetches. On a computer that holds `cargo-anneal` and not that toolchain, the four tests of `tests/proof.rs` fail, and what each prints is the number that `cargo anneal verify` ended with, `left: 2`. The workflow of the repository runs `cargo anneal setup` before the tests, so the command is written where a run reads it and not where a reader of the repository starts.

## What changes

- The paragraph of the section Testing of the readme that names `cargo anneal verify` names `cargo anneal setup` as the command that fetches the toolchain of anneal, and says that the tests of the proof fail without that toolchain.

## What stays out

- The tests of the proof print what they print now, and do not show what `cargo anneal verify` printed.
- The readme does not say how `quint`, Java or `cargo-anneal` are installed.
