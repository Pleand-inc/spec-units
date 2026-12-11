# apply-core

## Purpose

The rules that change the requirements of a spec live in a small crate of their own, so that a prover reads them without the rest of the tool and a reader sees how far the proof goes.

## Requirements

### Requirement: The rules for one requirement are proven

The crate `apply-core` holds one function for each rule that looks at a single requirement: the text of a requirement after a modify, whether a requirement stays after a remove, and the name of a requirement after a rename. `cargo anneal verify` proves against specs written in Lean 4 that, for every pair of names, a modify gives the named requirement its new text and leaves the text of every other, a remove takes out the named requirement and keeps every other, and a rename gives the named requirement its new name and leaves the name of every other. The proof holds no `sorry`.

#### Scenario: The core is verified

- **WHEN** `cargo anneal verify --request request.json` runs in `apply-core`
- **THEN** it reports the three functions verified and ends with 0

#### Scenario: A modify changes another requirement

- **WHEN** the rule of modify is changed so that a requirement with another name gets the new text
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A remove takes out another requirement

- **WHEN** the rule of remove is changed so that it keeps the named requirement and takes out every other
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A rename changes another requirement

- **WHEN** the rule of rename is changed so that a requirement with another name gets the new name
- **THEN** `cargo anneal verify` ends with 1

### Requirement: The list functions call the proven rules and are tested

The functions that walk the requirements of a spec to modify, remove and rename call the proven rules for each requirement. They and the function that adds a requirement are not proven, because the release of anneal that the proof is written against reads no function that builds a list. Tests of the crate cover them: adding keeps every other requirement, modifying changes one text, removing takes out one, and renaming changes one name and keeps its text.

#### Scenario: A requirement is added

- **WHEN** a requirement is added to a list of three
- **THEN** the list holds the three as they were, then the new one

#### Scenario: A requirement is renamed in a list

- **WHEN** one requirement of a list of three is renamed
- **THEN** its text and its place are as they were, and the other two are as they were

### Requirement: The readme says what is proven

The readme of the repository names the three proven rules, the command that proves them, the release of anneal the proof is written against, and what is tested and not proven.

#### Scenario: The readme is read

- **WHEN** a reader opens the section of the readme on what is proven
- **THEN** it names the three rules and says that the list functions and the adding of a requirement are tested and not proven
