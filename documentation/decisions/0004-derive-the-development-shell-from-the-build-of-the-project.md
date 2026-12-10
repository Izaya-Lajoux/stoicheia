---
status: superseded by ADR-0011
date: 2026-12-06
---

# Derive the development shell from the build of the project

## Context and Problem Statement

Developers need tools and libraries to work on the project;
checks and delivery need the same ones to build it.
Declared apart, the two drift,
and the project builds on one machine and fails on another.
What declares the tools and libraries that developers work with?

## Decision Drivers

- Developers build with what checks and delivery build with.
- Pure evaluation and a single lock file,
  which [ADR 0001](0001-make-nix-with-flakes-the-boundary.md) relies on.
- Nothing to install beyond the boundary.
- Little machinery to maintain.

## Considered Options

1. A development shell in the flake,
   derived from the package of the project
2. A development environment framework
   with its own configuration and lock file, such as devenv
3. The same framework inside the flake, in impure evaluation

## Decision Outcome

Chosen option: "A development shell in the flake,
derived from the package of the project",
because the shell then contains the build environment of the project
by construction,
under the same lock file and in pure evaluation.

### Consequences

- Good, because a dependency added to the build
  reaches the development shell without a second declaration.
- Good, because the shell starts on any machine
  that reaches the boundary.
- Bad, because nothing declares services or long-running processes,
  such as a database or a file watcher;
  each one needs a solution of its own.
- Bad, because tools for development only, such as formatters,
  still need a declaration of their own.

### Confirmation

In a fresh clone, the development shell builds and runs the project,
and `nix flake check` builds the same project.

## Pros and Cons of the Options

### A development environment framework with its own lock file

- Good, because its modules declare languages, services, processes
  and Git hooks.
- Bad, because its lock file pins inputs apart from the flake,
  so the hosts and the project can use two package sets.
- Bad, because every machine needs its command on top of Nix.

### The same framework inside the flake, in impure evaluation

- Good, because the lock file of the flake then pins its inputs.
- Bad, because impure evaluation gives up the guarantee
  that the boundary rests on.

## More Information

Revisit if development needs services or long-running processes.

- [Nixpkgs manual: `pkgs.mkShell`](https://nixos.org/manual/nixpkgs/stable/#sec-pkgs-mkShell)
- [Nix manual: `nix develop`](https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-develop)
- [devenv: using with flakes](https://devenv.sh/guides/using-with-flakes/)
