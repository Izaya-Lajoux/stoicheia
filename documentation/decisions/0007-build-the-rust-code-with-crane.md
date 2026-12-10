---
status: superseded by ADR-0013
date: 2026-12-06
---

# Build the Rust code with crane

## Context and Problem Statement

The project will grow into many crates with many dependencies.
The package, its tests and Clippy all compile the code.
If each of them also compiles every dependency again,
build time grows with the dependencies,
at each change, on each machine and in continuous integration.
Which builder turns the Rust code into Nix derivations?

## Decision Drivers

- A change to the code of the project does not rebuild its dependencies.
- One definition serves the package and every check.
- No generated file to keep in step with `Cargo.lock`.
- The builder uses the toolchain that the toolchain file names
  ([ADR 0005](0005-declare-the-rust-toolchain-apart-from-the-operating-system.md)).

## Considered Options

1. `buildRustPackage`, from Nixpkgs
2. crane
3. crate2nix, with one derivation per crate

## Decision Outcome

Chosen option: "crane",
because it builds the dependencies once, in a derivation of their own,
which the package, the tests and Clippy then reuse,
from `Cargo.lock` alone.

### Consequences

- Good, because a change to the code of the project
  rebuilds only the code of the project.
- Good, because Clippy, tests, documentation and audits
  each have a function that takes the same arguments.
- Good, because the development shell takes its toolchain
  from the same library.
- Bad, because crane is one more input outside Nixpkgs.
- Bad, because the dependencies form one block:
  a change to `Cargo.lock` rebuilds all of them.

### Confirmation

After a change to the code of the project alone,
`nix flake check` builds no dependency derivation again.

## Pros and Cons of the Options

### `buildRustPackage`, from Nixpkgs

- Good, because Nixpkgs provides it, with no extra input.
- Bad, because each derivation compiles every dependency again,
  so the package and each check rebuild them at every change.

### crate2nix, with one derivation per crate

- Good, because a change to one dependency
  rebuilds only that crate and what depends on it.
- Bad, because it either generates a `Cargo.nix`
  to regenerate after each change to the dependencies,
  or imports from a derivation during evaluation,
  which slows evaluation.

## More Information

Revisit if rebuilding every dependency
after a change to `Cargo.lock` costs too much:
crate2nix then splits that block.

- [crane](https://crane.dev/)
- [crane API: `buildDepsOnly`](https://crane.dev/API.html)
- [Nixpkgs manual: `buildRustPackage`](https://nixos.org/manual/nixpkgs/stable/#compiling-rust-applications-with-cargo)
- [crate2nix](https://github.com/nix-community/crate2nix)
