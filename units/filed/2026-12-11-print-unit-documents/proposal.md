# Print the documents of an open unit

## Why

A script that checks a unit needs more than its deltas. It may look in the design for a section or a date, or in the proposal for what the unit leaves out. With the JSON of `check` as it stands, such a script has to open `proposal.md` and `design.md` itself, and so has to know where the tool keeps them.

## What changes

- With `--json`, `check` prints the text of the proposal and of the design of each open unit.
- The version of the JSON becomes 2, since the fields of the output change.

## What stays out

- A filed unit is not printed. `check` reads the open units and the main specs, as before.
- The tool reads nothing in the two documents beyond the boxes to tick that it already looks for.
