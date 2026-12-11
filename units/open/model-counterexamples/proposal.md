# Show a counterexample for each rule of the model

## Why

The model of the life of a unit states four rules, and its invariant held two of them: a branch holds one open unit at most, and a unit that fails the check is not applied. A model that took a start on a shared branch, or applied a unit whose requirement changed, broke no invariant, so the model alone could not show that those two rules do anything. The invariant was also checked on 40 traces picked at random, which can pass over a state that breaks it, and the file held no run that a reader can follow from a rule left out to the state that it lets in.

## What changes

- The invariant of the model holds the four rules.
- The model as built holds a run for each rule that shows the step refused, and each of the four models with one rule left out holds a run that reaches a state that breaks the invariant.
- A test searches every state of the model as built for one that breaks the invariant, and searches each model with one rule left out for a counterexample.

## What stays out

- The replay of the traces against the binary stays as it is.
- The model keeps its size: two names of units and four branches. The search covers every state of that model, not every use of the tool.
