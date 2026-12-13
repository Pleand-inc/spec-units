# Say where the proof runs

## Why

The readme tells a reader to run `cargo anneal setup` once before the tests, and says that the tests of the proof fail without the toolchain that it fetches. It does not say that the toolchain is built for one kind of computer. On macOS on arm64, `cargo anneal setup` of `cargo-anneal` 0.2.0-alpha.18 fetches nothing and prints "error: the downloadable alpha toolchain requires x86-64 Linux with glibc", and the ten tests of `tests/proof.rs` that run `cargo anneal verify` fail there. A reader on such a computer follows the readme into that failure, and the readme does not tell them that the check of a pull request runs those tests.

## What changes

- The paragraph of the section Testing of the readme that names `cargo anneal verify` says that the toolchain of anneal is built for x86-64 Linux with glibc alone, that on another computer `cargo anneal setup` fetches nothing and the tests that run `cargo anneal verify` fail, and that the check of a pull request runs those tests.

## What stays out

- The tests that run `cargo anneal verify` run on every computer and print what they print now. None is skipped on a computer that the toolchain is not built for.
- The readme names no way to run the proof on another computer: no container, no emulator and no virtual machine.
