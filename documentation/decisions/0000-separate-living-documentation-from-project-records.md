---
status: accepted
date: 2026-12-06
---

# Separate living documentation from project records

## Context and Problem Statement

The repository will hold the game for years,
and its code will keep changing.
Two kinds of writing then live side by side:
documentation that must stay true of the current code,
and records of the project's own work, such as decisions,
that must stay true of the moment they were written.
How does the repository organize them?

## Decision Drivers

- Documentation stays true while the code changes.
- The reasons for a past choice stay readable after the code moves on.
- A clone of the repository holds everything needed to work on it.
- Each document serves one purpose, so that it stays small.

## Considered Options

1. A single README
2. Diátaxis for every document, with decisions as explanation
3. Diátaxis for living documentation, with project records apart
4. An external wiki

## Decision Outcome

Chosen option: "Diátaxis for living documentation,
with project records apart",
because the two kinds age in opposite ways:
living documentation changes with the code,
a record keeps the reasoning of its time,
and each structure then serves one of them.

### Consequences

- Good, because each living page keeps the single purpose
  of its Diátaxis type.
- Good, because a record keeps its reasoning
  after the code that it describes has changed.
- Good, because one commit changes the code
  and the documents that it affects.
- Bad, because the repository holds more files than a single README,
  and keeping each one small takes discipline.

### Confirmation

Every document belongs to exactly one Diátaxis type
or one kind of project record.

## Pros and Cons of the Options

### A single README

- Good, because one file is the smallest structure.
- Bad, because one page then mixes the showcase, the guides,
  the reference and the reasons, and grows with all of them.

### Diátaxis for every document, with decisions as explanation

- Good, because one framework covers every document.
- Bad, because an explanation changes with the product,
  while a decision record keeps the reasoning of its time.

### An external wiki

- Good, because it allows edits without a commit.
- Bad, because a clone of the repository does not contain it.
- Bad, because one change cannot update the code
  and its documentation together.

## More Information

The [writing style](../reference/writing-style.md)
sets the conventions that follow from this decision.

Revisit if the living documentation drifts from the code
despite those conventions.

- [Diátaxis](https://diataxis.fr/)
- [Architectural decision records](https://adr.github.io/)
- [MADR](https://adr.github.io/madr/)
