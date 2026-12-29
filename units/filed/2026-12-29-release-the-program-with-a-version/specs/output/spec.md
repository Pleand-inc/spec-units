## ADDED Requirements

### Requirement: The binary names its version and the commit it was built from

`spec-units --version` prints one line: `spec-units`, the version of the package `spec-units` in `Cargo.toml`, and between round brackets the commit of the repository that the binary was built from. It ends with 0. The readme says of `--version` what it prints.

#### Scenario: The readme on the line

- **WHEN** the readme is searched for `--version`
- **THEN** each sentence that says what it prints names the version and the commit, and none says that it prints the commit alone

#### Scenario: The version is asked

- **WHEN** `spec-units --version` runs on a binary built from a clone of the repository whose `Cargo.toml` gives the version `0.1.0`
- **THEN** it prints `spec-units 0.1.0 (<commit>)` with the commit that the clone stood at, and nothing else, and ends with 0

#### Scenario: A build that is told no commit

- **WHEN** `spec-units --version` runs on a binary that was built outside a clone of the repository and without a commit named in `SPEC_UNITS_COMMIT`
- **THEN** it prints the version, and `of no named commit` between the brackets

## REMOVED Requirements

### Requirement: The binary names the commit it was built from

**Reason**: The line of `--version` holds the version of the package before the commit, so that the tag of a release and what its program prints agree.

**Migration**: "The binary names its version and the commit it was built from" holds the scenario "The version is asked" with the new line. A caller that read the commit as the second word of the line reads it between the round brackets.
