## ADDED Requirements

### Requirement: The skill says where a thing met during a unit goes

The skill says that a thing that the work meets and that the unit was not started for is written with `spec-units find <spec> <requirement> --kind <kind> --seen <text>`, and not into a list outside the repository. It gives the two kinds: `broken` for a requirement that the code does not keep, and `waiting` for what cannot be settled now, because the check needs the merge, because the spec does not hold the requirement yet, or because a person owes an answer. It says that the command takes a requirement by the name that the spec gives it, and that a thing seen before is written at the same requirement. For a requirement that the spec does not hold yet, it says to read the findings of that spec first and to take the name that one of them gives it. It says that a finding that is met while no unit is open is written in a branch of its own, and that both sides of a conflict in a finding are kept.

#### Scenario: The skill is read for the place of a finding

- **WHEN** the part of the skill that names `spec-units find` is read
- **THEN** it holds the call with `--kind` and `--seen`, both kinds with what each is for, the list outside the repository as the place where nothing is written, the name as the spec gives it, the same requirement for a thing seen before, the reading of the findings of the spec before a requirement that it does not hold is named, the branch of its own when no unit is open, and the keeping of both sides of a conflict

### Requirement: The skill says how a finding is settled

The skill says that a unit that modifies, removes or renames a requirement with a sighting of the kind `broken` mends the fault and takes those sightings out before `spec-units apply`, and that a unit that mends a fault modifies its requirement in a delta, with a scenario that shows the fault. It says that a sighting of the kind `broken` that turns out to be wrong is taken out in the same way, by a unit whose delta names the requirement. It says that a file with no sighting left is removed. It says that a sighting of the kind `waiting` is taken out in any branch, by the unit that adds its requirement or in a commit whose message says what was seen, and that a unit that renames or removes a requirement gives its waiting finding the new name or takes it out.

#### Scenario: The skill is read for the settling of a finding

- **WHEN** the part of the skill on the settling of a finding is read
- **THEN** it names the units that modify, remove or rename the requirement, the mending and the taking out of the sightings of the kind `broken` before `spec-units apply`, the delta with the scenario that shows the fault, the delta for a sighting that was wrong, and the removal of a file with no sighting left
- **AND** for a sighting of the kind `waiting` it names any branch, with the unit that adds its requirement or the commit whose message says what was seen, and the unit that renames or removes the requirement
