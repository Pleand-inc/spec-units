# unit-life

## Purpose

The life of a unit, from its start to its filing, is written as a model that a machine walks, so that the rules between the commands are checked on many orders of steps and not on a few examples.

## Requirements

### Requirement: A model states the life of a unit

`models/unit-life.qnt` is a Quint model of a branch, the open units and the filed units. Its steps are to start a unit, to write or erase a file of a unit, to change the main spec under a unit, to switch the branch, to check and to apply. In the model a branch holds one open unit at most, a shared branch takes no start, and a unit is applied only when the check passes and no requirement it touches changed after it began. The invariant of the model holds these four rules.

#### Scenario: The model keeps its four rules on the traces

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** no state holds two open units, no unit was started on a shared branch, no unit was applied while the check failed, and no unit was applied after a requirement it touches changed

#### Scenario: A step that breaks a rule is refused in a run

- **WHEN** the runs of the model as built are tested
- **THEN** a second start, a start on a shared branch, an apply of a unit that fails the check, an apply of a unit with a list of tasks and an apply of a unit whose requirement changed are each refused, and the invariant holds after each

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

### Requirement: Every state of the model keeps the rules

A test searches every state that the model as built reaches, and no state breaks the invariant. A pass is read as a pass of the model, with its two names of units and its four branches, and not as a pass of the tool.

#### Scenario: The search of the model as built

- **WHEN** the test searches every state of the model as built
- **THEN** the search ends with no state left to visit and no state that breaks the invariant

### Requirement: A rule left out gives a counterexample

Each of the four models that differ from the first in one rule holds a run that takes the step that the rule refuses and reaches a state that breaks the invariant. The search of every state finds a counterexample in each of the four.

#### Scenario: The run of a model with one rule left out

- **WHEN** the run of the model that takes a second start, of the model that takes a start on a shared branch, of the model that applies a unit that fails the check, or of the model that applies a unit whose requirement changed is tested
- **THEN** the step is taken and the invariant is broken

#### Scenario: The search of a model with one rule left out

- **WHEN** the test searches every state of one of the four models
- **THEN** the search ends with a state that breaks the invariant
