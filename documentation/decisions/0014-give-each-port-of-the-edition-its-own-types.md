---
status: accepted
date: 2026-12-11
---

# Give each port of the edition its own types

## Context and Problem Statement

The module `edition` reads the content through one driven port,
`for-reading-content`, whose package holds the model of the document:
`Document`, `Chapter`, `Section`, `Block`, `Inline` and their parts.
A second driven port will write an edition,
first in Markdown, then in PDF,
and it needs a document to write.
Where does the model of the document live
when two ports of the same module need it?

## Decision Drivers

- The rules of the document that this repository produces
  apply to the repository itself:
  a port depends on no other package of the repository but the shared kernel
  (rule R1, `content/06-gabarit-hexagonal.source`).
- A shared kernel is a relation between two modules,
  so it needs two modules at least
  (Evans, 2003; `content/06-gabarit-hexagonal.source`,
  the table of the sub-templates).
- The repository has one module, `edition`.
- An edition writes what the application computed,
  not what the reader read:
  the outline, the blocks that `@generated` names,
  the numbers and the titles that a cross-reference points to.

## Considered Options

1. Each port defines its own types, and the application translates
2. A shared kernel that holds the model
3. The writing port depends on the reading port

## Decision Outcome

Chosen option: "Each port defines its own types, and the application translates",
because it is what the document prescribes without a shared kernel:
"each port defines its own types;
the connectors and the applications translate"
(`content/06-gabarit-hexagonal.source`, the table of the other forms).

### Consequences

- Good, because each port changes for its own reason:
  a new mark of the source format touches the reading port,
  a new need of a page touches the writing port.
- Good, because the writing port receives a document already resolved,
  so no adapter computes an outline or a number again.
- Bad, because the model exists twice,
  and the application holds the translation between them.

### Confirmation

The package of the writing port depends on no package of the repository,
and `check` passes.

## Pros and Cons of the Options

### A shared kernel that holds the model

- Good, because one model serves both ports, without translation.
- Bad, because a shared kernel needs two modules,
  and the repository has one:
  the document's own criterion refuses it.

### The writing port depends on the reading port

- Good, because it needs no new type.
- Bad, because it breaks rule R1:
  a change of the source format would then reach every edition.

## More Information

Revisit if the translation turns out to copy each type one for one,
with nothing that the application computes:
the two models would then be one,
and a second module with a shared kernel would deserve a look.

- Eric Evans, *Domain-Driven Design*, Addison-Wesley, 2003:
  shared kernel.
- [Hexagonal architecture](https://alistair.cockburn.us/hexagonal-architecture)
