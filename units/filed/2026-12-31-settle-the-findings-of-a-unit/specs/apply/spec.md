## ADDED Requirements

### Requirement: Apply refuses a unit that leaves its requirement broken

For each requirement that a delta modifies, removes or renames and whose finding holds a sighting of the kind `broken`, `apply` reports a problem of the kind `requirement-broken` with the path of the finding, the line of its first such sighting, the unit, the spec and the requirement. It then ends with 1 and changes no file. A renamed requirement is looked up under the name that it has in the main spec. The message says what to do: mend the fault, and take each sighting of the kind `broken` out of the finding, or the file when no other sighting is in it. A sighting of the kind `broken` stops no unit whose deltas do not modify, remove or rename its requirement, and a sighting of the kind `waiting` stops none. `apply` changes no finding. A finding that `check` fails stops each unit, as every other problem of `check` does.

#### Scenario: The requirements of the unit are broken

- **WHEN** a unit modifies one requirement, removes a second and renames a third, each has a finding whose first sighting is of the kind `waiting` and whose second is of the kind `broken`, and `spec-units apply` runs
- **THEN** the command reports three problems of the kind `requirement-broken`, each with the path of the finding, the line of its second sighting, the unit, the spec and the requirement, and ends with 1
- **AND** each message names the mending of the fault, the taking out of the sightings of the kind `broken`, and the removal of the file when no other sighting is in it
- **AND** every file of the repository is as it was

#### Scenario: The unit settled its finding

- **WHEN** a finding of the kind `broken` stands at the commit in `base`, the unit modifies its requirement and removed the file, and `spec-units apply` runs
- **THEN** the unit is filed and the command ends with 0

#### Scenario: Another requirement is broken

- **WHEN** a requirement of the same spec that no delta names has a finding of the kind `broken`, and so has a requirement of another spec with the name of one that the unit modifies
- **THEN** `spec-units apply` ends with 0, and both findings are as they were

#### Scenario: The requirement of the unit waits

- **WHEN** the requirements that a unit modifies, removes, renames and adds each have a finding with sightings of the kind `waiting` alone
- **THEN** `spec-units apply` ends with 0, and the four findings are as they were, the one of the renamed requirement under its old name

#### Scenario: A finding of another requirement cannot be read

- **WHEN** the finding of a requirement that no delta names holds a line `<<<<<<< HEAD`, and `spec-units apply` runs on a whole unit
- **THEN** the command prints the problem that `spec-units check` prints for the finding, ends with 1 and changes no file

#### Scenario: A requirement is broken and changed

- **WHEN** a requirement that the unit modifies has a finding of the kind `broken` and got another text in the main spec after the unit began
- **THEN** `spec-units apply` reports one problem of the kind `requirement-changed` and one of the kind `requirement-broken`, and ends with 1
