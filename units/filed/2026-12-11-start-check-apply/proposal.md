# Start, check and apply

## Why

A repository that keeps specs beside its code needs three acts on them: beginning a unit of work, checking that a unit is whole, and writing a finished unit into the specs. Done by hand, each act goes wrong in its own way. A folder is made on the wrong branch, a delta names a requirement that is not there, or half of a change reaches the specs and the other half does not.

## What changes

- The command `start` makes the folder of a unit and writes where the unit begins.
- The command `check` reads every spec and every open unit, and names each problem by its file.
- The command `apply` writes the deltas of a checked unit into the main specs and files the unit, whole or not at all.
- Each command prints lines for a person, or one JSON object with a version.
- A model of the life of a unit is replayed against the binary.
- Three rules that `apply` follows for a requirement are proven in Lean 4.
- A skill gives a coding agent the 12 steps of a session.
- The repository is offered under MIT or Apache-2.0.

## What stays out

- A unit holds no list of tasks. The scenarios of its deltas are the steps of the work.
- The tool makes no commit and no branch. It reads git and writes files.
