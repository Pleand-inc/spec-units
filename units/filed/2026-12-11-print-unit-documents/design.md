# Design

## Two fields of a unit

Each open unit in the JSON of `check` gains the fields `proposal` and `design`. Each holds the text of the file as it is on disk, or null when the unit lacks the file. The field `lacks` stays, so a script that asks only whether a file is there reads what it read before.

## The version

The fields of the output change, so the version becomes 2 in the same commit, and `tests/fields/version-2.txt` holds the fields. The file of version 1 stays as the record of that version. `start` and `apply` print the same fields as before under the new number, since one number covers the three commands.

## A file that is not text

A document that is not valid UTF-8 is printed as null and named as a problem of the kind `document-unreadable`, with its path. The unit is not said to lack the file, since the file is there.
