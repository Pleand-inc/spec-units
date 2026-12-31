# unit-life

## Purpose

The life of a unit, from its start to its filing, is written as a model that a machine walks, so that the rules between the commands are checked on many orders of steps and not on a few examples.

## Requirements

### Requirement: A model states the life of a unit

`models/unit-life.qnt` is a Quint model of a branch, the open units, the filed units and the findings. Its steps are to start a unit, to write or erase a file of a unit, to change the main spec under a unit, to rebase a unit, to switch the branch, to check, to apply, to find, to settle a broken requirement and to close a waiting one. The model holds six rules. Four are of the units: a branch holds one open unit at most, a shared branch takes no start, a unit is applied only when the check passes, and only when no requirement it touches changed after it began or after its last rebase. Two are of the findings: a unit is applied only when no requirement it touches is broken, and a requirement has one finding at most. The invariant of the model holds these six rules.

#### Scenario: The model keeps its four rules on the traces

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** no state holds two open units, no unit was started on a shared branch, no unit was applied while the check failed, and no unit was applied after a requirement it touches changed with no rebase after the change

#### Scenario: The model keeps the two rules of the findings on the traces

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** no unit was applied while a requirement it touches was broken, and no requirement got a second finding

#### Scenario: A step that breaks a rule is refused in a run

- **WHEN** the runs of the model as built are tested
- **THEN** a second start, a start on a shared branch, an apply of a unit that fails the check, an apply of a unit with a list of tasks, an apply of a unit whose requirement changed and an apply of a unit whose requirement is broken are each refused, and the invariant holds after each

#### Scenario: The runs write, check and switch

- **WHEN** the runs of the model as built are tested
- **THEN** a unit whose proposal, design and delta are written one after the other passes the check and is applied, and a start after a switch to a shared branch is refused

#### Scenario: The invariant is broken with one rule left out

- **WHEN** the runs of the six models that each leave out one of the six rules are tested
- **THEN** each reaches a state that breaks the invariant

### Requirement: The tool does what the model does

A test takes traces from a run of the model, does each step of each trace on a scratch repository with the binary, and compares what the binary took, refused and left on the disk with the state of the model. The traces are made by the run, not kept in the repository.

#### Scenario: The traces are replayed

- **WHEN** the test replays 40 traces of 50 steps
- **THEN** the binary agrees with the model at each step
- **AND** the traces hold a start taken, a start refused for an open unit, a start refused for a shared branch, a check passed, a check failed, an apply taken, an apply refused for a failed check and an apply refused for a changed requirement

### Requirement: A model with one rule broken is refused

The file holds six models that differ from the first in one rule each: one takes a second start, one takes a start on a shared branch, one applies a unit that fails the check, one applies a unit whose requirement changed, one applies a unit whose requirement is broken, and one gives a requirement a second finding. The replay of each differs from the binary.

#### Scenario: A broken model is replayed

- **WHEN** the test replays traces of the model that takes a second start, of the one that takes a start on a shared branch, of the one that applies a unit that fails the check, of the one that applies a unit whose requirement changed, of the one that applies a unit whose requirement is broken, or of the one that gives a requirement a second finding
- **THEN** one trace or more differs from what the binary does

### Requirement: Every state of the model keeps the rules

A test searches every state that the model as built reaches, and no state breaks the invariant. A pass is read as a pass of the model, with its two names of units, its two requirements and its four branches, and not as a pass of the tool.

#### Scenario: The search of the model as built

- **WHEN** the test searches every state of the model as built
- **THEN** the search ends with no state left to visit and no state that breaks the invariant

### Requirement: A rule left out gives a counterexample

Each of the six models that differ from the first in one rule holds a run that takes the step that the rule refuses and reaches a state that breaks the invariant. The search of every state finds a counterexample in each of the six.

#### Scenario: The run of a model with one rule left out

- **WHEN** the run of the model that takes a second start, of the model that takes a start on a shared branch, of the model that applies a unit that fails the check, of the model that applies a unit whose requirement changed, of the model that applies a unit whose requirement is broken, or of the model that gives a requirement a second finding is tested
- **THEN** the step is taken and the invariant is broken

#### Scenario: The search of a model with one rule left out

- **WHEN** the test searches every state of one of the six models
- **THEN** the search ends with a state that breaks the invariant

### Requirement: A rebase in the model moves the beginning of a unit

In the model a rebase takes an open unit out of the units whose requirement changed, and a change of the main spec after it puts the unit back. A rebase of a name that no open unit has is refused. The replay of the traces does the step with `spec-units rebase` of the binary.

#### Scenario: The runs of a rebase

- **WHEN** the runs of the model as built are tested
- **THEN** a whole unit whose requirement changed is applied after its rebase, the same unit is refused when the main spec changes once more between the rebase and the apply, a rebase with no open unit is refused, and the invariant holds after each

#### Scenario: The traces hold a rebase

- **WHEN** the test replays 40 traces of 50 steps
- **THEN** the binary agrees with the model at each step
- **AND** the traces hold a rebase refused, an apply taken after the rebase of a unit whose requirement had changed, and an apply refused for a requirement that changed after a rebase

### Requirement: The findings in the model are written, settled and closed

In the model each unit touches one requirement of its own. A find makes a requirement broken or waiting, on any branch, with or without an open unit, and one requirement can be both. Only an open unit that touches a broken requirement settles it, and a waiting one is closed with no unit. Neither step changes the other kind.

#### Scenario: The runs of the findings

- **WHEN** the runs of the model as built are tested
- **THEN** a whole unit whose requirement is broken is not applied, and is applied after it settled the requirement
- **AND** a whole unit is applied while the requirement of another unit is broken, and while its own is waiting, and what was broken or waiting stays so
- **AND** a unit cannot settle a requirement that it does not touch
- **AND** a requirement that was found broken and then waiting is both, with no second finding, and a waiting requirement is closed with no open unit
- **AND** the invariant holds at the end of each run

#### Scenario: The steps on the findings in the traces

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** the traces hold a find with no open unit on a work branch, on `develop` and on `main`
- **AND** each settling is by an open unit that touches the requirement and leaves the waiting requirements as they were, one of a requirement that also waits among them
- **AND** each closing leaves the broken requirements as they were, one of a requirement that is also broken among them

### Requirement: The replay writes, settles and closes findings

The replay does a find with `spec-units find` of the binary. It settles a requirement by taking the sightings of the kind `broken` out of its finding, and closes one by taking out those of the kind `waiting`, and removes the file when no sighting is left. It commits the findings after each of the three, so that they stand at the commit at which a later unit begins. After each step it compares the broken and the waiting requirements of the model with the findings on the disk, and whether the model gave a requirement a second finding with whether two files on the disk name one requirement.

#### Scenario: A step on a finding is replayed

- **WHEN** the replay does a find, a settling or a closing
- **THEN** a find is a run of `spec-units find` whose exit code is compared with the model, and each of the three leaves one new commit that changes `findings/`
- **AND** a requirement that is broken or waiting on the disk and not in the model, or in the model and not on the disk, fails the replay at that step

#### Scenario: A second finding in the model alone

- **WHEN** the test replays traces of the model that gives a requirement a second finding
- **THEN** a trace differs at the step at which the model gives the second finding, because no two files on the disk name one requirement

#### Scenario: The traces hold the findings

- **WHEN** the test replays 40 traces of 50 steps
- **THEN** the binary agrees with the model at each step
- **AND** the traces hold a find for a requirement that has a finding, a requirement settled, a requirement closed, an apply refused for a broken requirement alone, an apply taken after the unit settled its requirement, an apply taken while the requirement of another unit is broken, and an apply taken while the requirement of the unit is waiting
