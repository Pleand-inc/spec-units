# unit-life

## Purpose

The life of a unit, from its start to its filing, is written as a model that a machine walks, so that the rules between the commands are checked on many orders of steps and not on a few examples.

## Requirements

### Requirement: A model states the life of a unit

`models/unit-life.qnt` is a Quint model of a branch, the open units and the filed units. Its steps are to start a unit, to write or erase a file of a unit, to change the main spec under a unit, to switch the branch, to check and to apply. In the model a branch holds one open unit at most, a shared branch takes no start, and a unit is applied only when the check passes and no requirement it touches changed after it began.

#### Scenario: The model keeps its two rules

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** no state holds two open units, and no unit was applied while the check failed

### Requirement: The tool does what the model does

A test takes traces from a run of the model, does each step of each trace on a scratch repository with the binary, and compares what the binary took, refused and left on the disk with the state of the model. The traces are made by the run, not kept in the repository.

#### Scenario: The traces are replayed

- **WHEN** the test replays 40 traces of 50 steps
- **THEN** the binary agrees with the model at each step
- **AND** the traces hold a start taken, a start refused for an open unit, a start refused for a shared branch, a check passed, a check failed, an apply taken, an apply refused for a failed check and an apply refused for a changed requirement

### Requirement: A model with one rule broken is refused

The file holds four models that differ from the first in one rule each: one takes a second start, one takes a start on a shared branch, one applies a unit that fails the check, and one applies a unit whose requirement changed. The replay of each differs from the binary.

#### Scenario: A broken model is replayed

- **WHEN** the test replays traces of one of the four models
- **THEN** one trace or more differs from what the binary does
