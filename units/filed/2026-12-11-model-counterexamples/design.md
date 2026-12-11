# Design

## Two rules join the invariant

The model notes in `startedOnShared` that a start was taken on a shared branch, and in `appliedChanged` that a unit was applied while a requirement it touches had changed, as it already notes in `appliedUnchecked` that a unit was applied while the check failed. The invariant `safe` holds the four: one open unit at most, no start taken on a shared branch, no unit applied while the check failed, no unit applied after a change under it. The replay reads the variables it read before, so the two new ones change nothing in it.

## A run for each rule

The file holds the runs as Quint tests. In the model as built, a run for each rule ends at the step that the rule refuses and expects the refusal and the invariant; one more run applies a whole unit. In each model with one rule left out, one run takes the same steps and expects the step taken and the invariant broken. A test runs them with `quint test` on the backend in TypeScript, which needs no download.

## The search of every state

`quint verify` with TLC walks every state that the model reaches. The test expects no state that breaks the invariant in the model as built, with no state left to visit, and a counterexample in each of the four other models. The searches run one at a time, since each starts a server on the same port, and each runs in a folder of its own outside the repository, since the search writes its files where it runs. The search needs Java, and `quint` fetches the checker the first time it is asked for it.

## What a pass says

A pass of the search says that the rules of the model hold on every order of its steps, for two names and four branches. It says nothing of the binary by itself: the replay is what ties the binary to the model, on the traces that it takes.
