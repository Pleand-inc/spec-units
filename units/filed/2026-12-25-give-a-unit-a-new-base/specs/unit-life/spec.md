## MODIFIED Requirements

### Requirement: A model states the life of a unit

`models/unit-life.qnt` is a Quint model of a branch, the open units and the filed units. Its steps are to start a unit, to write or erase a file of a unit, to change the main spec under a unit, to rebase a unit, to switch the branch, to check and to apply. In the model a branch holds one open unit at most, a shared branch takes no start, and a unit is applied only when the check passes and no requirement it touches changed after it began or after its last rebase. The invariant of the model holds these four rules.

#### Scenario: The model keeps its four rules on the traces

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** no state holds two open units, no unit was started on a shared branch, no unit was applied while the check failed, and no unit was applied after a requirement it touches changed with no rebase after the change

#### Scenario: A step that breaks a rule is refused in a run

- **WHEN** the runs of the model as built are tested
- **THEN** a second start, a start on a shared branch, an apply of a unit that fails the check, an apply of a unit with a list of tasks and an apply of a unit whose requirement changed are each refused, and the invariant holds after each

#### Scenario: The runs write, check and switch

- **WHEN** the runs of the model as built are tested
- **THEN** a unit whose proposal, design and delta are written one after the other passes the check and is applied, and a start after a switch to a shared branch is refused

#### Scenario: The invariant is broken with one rule left out

- **WHEN** the runs of the four models that each leave out one of the four rules are tested
- **THEN** each reaches a state that breaks the invariant

## ADDED Requirements

### Requirement: A rebase in the model moves the beginning of a unit

In the model a rebase takes an open unit out of the units whose requirement changed, and a change of the main spec after it puts the unit back. A rebase of a name that no open unit has is refused. The replay of the traces does the step with `spec-units rebase` of the binary.

#### Scenario: The runs of a rebase

- **WHEN** the runs of the model as built are tested
- **THEN** a whole unit whose requirement changed is applied after its rebase, the same unit is refused when the main spec changes once more between the rebase and the apply, a rebase with no open unit is refused, and the invariant holds after each

#### Scenario: The traces hold a rebase

- **WHEN** the test replays 40 traces of 50 steps
- **THEN** the binary agrees with the model at each step
- **AND** the traces hold a rebase refused, an apply taken after the rebase of a unit whose requirement had changed, and an apply refused for a requirement that changed after a rebase
