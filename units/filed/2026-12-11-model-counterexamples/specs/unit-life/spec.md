## MODIFIED Requirements

### Requirement: A model states the life of a unit

`models/unit-life.qnt` is a Quint model of a branch, the open units and the filed units. Its steps are to start a unit, to write or erase a file of a unit, to change the main spec under a unit, to switch the branch, to check and to apply. In the model a branch holds one open unit at most, a shared branch takes no start, and a unit is applied only when the check passes and no requirement it touches changed after it began. The invariant of the model holds these four rules.

#### Scenario: The model keeps its four rules on the traces

- **WHEN** Quint runs the model for 40 traces of 50 steps
- **THEN** no state holds two open units, no unit was started on a shared branch, no unit was applied while the check failed, and no unit was applied after a requirement it touches changed

#### Scenario: A step that breaks a rule is refused in a run

- **WHEN** the runs of the model as built are tested
- **THEN** a second start, a start on a shared branch, an apply of a unit that fails the check, an apply of a unit with a list of tasks and an apply of a unit whose requirement changed are each refused, and the invariant holds after each

## ADDED Requirements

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
