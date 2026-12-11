# Design

## The crate and its core

The binary is one crate with no dependency beyond the standard library and the crate `apply-core`. It reads git by calling `git`.

`apply-core` holds the rules that change the list of requirements of a spec. It is a crate of its own, with no standard library, so that a prover reads it without the rest of the tool. A requirement is a pair of numbers there, one for its name and one for its text; the binary keeps the names and texts and hands the core their numbers.

## What is proven and what is tested

`cargo anneal verify` proves three functions of the core, one for each rule that looks at a single requirement: the text after a modify, whether it stays after a remove, and the name after a rename. The proof is of the compiled function, for every pair of names.

The functions that walk the list call these rules and are not proven, and neither is the adding of a requirement. The release of anneal that the proof was written against, 0.2.0-alpha.18, reads no function that builds a list. The tests of the core cover the list functions.

## Whole or nothing

`apply` first computes every file it will write, with no file touched. It then writes each new spec beside its place and renames it in, and keeps a journal of what it did. When an act fails, it walks the journal backwards. A failure it cannot undo is reported as its own kind of problem.

## The model

`models/unit-life.qnt` is a Quint model of a branch, its open units and its filed units. A test asks Quint for traces of the model, runs each step against the binary in a scratch repository, and compares what the binary did with what the model did. Four models that differ from it in one rule each are replayed the same way, and each has to differ from the binary.

## Output

A command prints its problems to the error stream, one per line, each with the path it is about. With `--json` it prints one object and nothing else. The object carries a `version`, and a test holds the fields of each version, so a field that changes fails the test until the version is raised.
