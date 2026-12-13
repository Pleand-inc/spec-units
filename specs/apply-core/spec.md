# apply-core

## Purpose

The rules that change the requirements of a spec live in a small crate of their own, so that a prover reads them without the rest of the tool and a reader sees how far the proof goes.

## Requirements

### Requirement: The rules for one requirement are proven

The crate `apply-core` holds four functions for the rules that look at a single requirement: `is_modified`, whether a requirement is the one that a modify names; `body_after_modify`, the text of a requirement after a modify, given that answer; `stays_after_remove`, whether a requirement stays after a remove; and `name_after_rename`, the name of a requirement after a rename. Each takes three arguments or fewer, and `body_after_modify` takes the answer, the text and the new text, in that order. `cargo anneal verify` proves against specs written in Lean 4 that, for every pair of names, `is_modified` is true for the named requirement and false for every other, a remove takes out the named requirement and keeps every other, and a rename gives the named requirement its new name and leaves the name of every other, and that `body_after_modify` gives the new text when the answer is true and the text as it was when the answer is false. The proof holds no `sorry`.

#### Scenario: The core is verified

- **WHEN** `cargo anneal verify --request request.json` runs in `apply-core`
- **THEN** it reports the four functions verified and ends with 0

#### Scenario: A modify changes another requirement

- **WHEN** the rule of modify is changed so that a requirement with another name gets the new text
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A modify leaves the text of the named requirement

- **WHEN** `body_after_modify` is changed so that it gives the text as it was when the answer is true
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: No requirement is the one that a modify names

- **WHEN** `is_modified` is changed so that it is false for every pair of names
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: Every requirement is the one that a modify names

- **WHEN** `is_modified` is changed so that it is true for every pair of names
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A remove takes out another requirement

- **WHEN** the rule of remove is changed so that it keeps the named requirement and takes out every other
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A remove keeps the named requirement

- **WHEN** the rule of remove is changed so that every requirement stays
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A remove takes out every requirement

- **WHEN** the rule of remove is changed so that no requirement stays
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A rename changes another requirement

- **WHEN** the rule of rename is changed so that a requirement with another name gets the new name
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: A rename leaves the name of the named requirement

- **WHEN** the rule of rename is changed so that every requirement keeps its name
- **THEN** `cargo anneal verify` ends with 1

#### Scenario: The arguments of the proven functions

- **WHEN** the four proven functions are read
- **THEN** none takes more than three arguments

#### Scenario: The rule of modify is given an answer

- **WHEN** `body_after_modify` is given true, a text and a new text, and then false with the same two
- **THEN** it gives the new text for true and the text for false

#### Scenario: The proof is searched for sorry

- **WHEN** `apply-core/proof/Spec.lean` and `apply-core/proof/Proof.lean` are searched for the word `sorry`
- **THEN** it is not found

### Requirement: The list functions call the proven rules and are tested

The functions that walk the requirements of a spec to modify, remove and rename call the proven rules for each requirement. The function that modifies hands the answer of `is_modified` for a requirement to `body_after_modify`. They and the function that adds a requirement are not proven, because the release of anneal that the proof is written against reads no function that builds a list. Tests of the crate cover them: adding keeps every other requirement, modifying changes one text, removing takes out one, and renaming changes one name and keeps its text.

#### Scenario: A requirement is added

- **WHEN** a requirement is added to a list of three
- **THEN** the list holds the three as they were, then the new one

#### Scenario: A requirement is renamed in a list

- **WHEN** one requirement of a list of three is renamed
- **THEN** its text and its place are as they were, and the other two are as they were

#### Scenario: A requirement is modified in a list

- **WHEN** one requirement of a list of three is modified
- **THEN** it holds the new text under its name and in its place, and the other two are as they were

#### Scenario: A requirement is removed from a list

- **WHEN** one requirement of a list of three is removed
- **THEN** the list holds the other two as they were, in their order

#### Scenario: The list functions are read

- **WHEN** the functions of `apply-core/src/lib.rs` that modify, remove and rename are read
- **THEN** the one that modifies gives `body_after_modify` the answer of `is_modified`, the one that removes calls `stays_after_remove`, and the one that renames calls `name_after_rename`

#### Scenario: The functions that the proof reads

- **WHEN** the functions that `apply-core/request.json` names for the proof are read
- **THEN** they are the four proven functions, and no function that walks or builds a list

#### Scenario: The tests of the crate

- **WHEN** `cargo test` runs the tests of `apply-core`
- **THEN** the tests of adding, modifying, removing and renaming are among them, and each passes

### Requirement: The readme says what is proven

The readme of the repository names the four proven functions with what is proven of each, the command that proves them, the release of anneal the proof is written against, and what is tested and not proven.

#### Scenario: The readme is read

- **WHEN** a reader opens the section of the readme on what is proven
- **THEN** it names the four functions and says that the list functions and the adding of a requirement are tested and not proven

#### Scenario: What the readme gives of the proof

- **WHEN** the section of the readme on what is proven is read
- **THEN** it holds, for each of the four functions, a statement of what is proven of it, the command `cargo anneal verify --request request.json`, and the release of anneal that the proof is written against
