---
status: accepted
date: 2026-12-09
---

# Declare the development shell with the modules of devenv

## Context and Problem Statement

Developers need tools and libraries to work on the game;
checks and delivery need the same ones to build it.
Declared apart, the two drift,
and the game builds on one machine and fails on another.
[ADR 0010](0010-make-nix-with-devenv-the-boundary.md)
makes devenv the boundary, and devenv provides its own shell.
What declares the tools and libraries that developers work with?

## Decision Drivers

- Developers build with what checks and delivery build with.
- A single lock file, which
  [ADR 0010](0010-make-nix-with-devenv-the-boundary.md) relies on.
- Nothing to install beyond the boundary.
- Little machinery to maintain.

## Considered Options

1. The shell of devenv, declared with its language modules,
   from the files that the build also reads
2. The shell of devenv, derived from the package of the game

## Decision Outcome

Chosen option: "The shell of devenv, declared with its language modules,
from the files that the build also reads",
because the language module of Rust and the build of the game
read the same toolchain file under the same lock file,
so the shell and the build get the same toolchain
without code of the repository between them.

### Consequences

- Good, because the language modules of devenv
  set up the shell, its editor integration and its tools
  without code of the repository.
- Good, because the shell, its scripts, the formatters
  and the Git hooks come from one configuration.
- Bad, because a library that the build of the game adds
  does not reach the shell by itself:
  the shell needs a declaration of its own,
  and the two can drift.
- Bad, because the shell depends on the language modules of devenv
  and on what they choose to install.

### Confirmation

In the development shell,
`cargo` comes from the store path of the toolchain
that the build of the game uses,
and `devenv build outputs` builds the same game.

## Pros and Cons of the Options

### The shell of devenv, derived from the package of the game

- Good, because a dependency added to the build
  reaches the shell without a second declaration.
- Bad, because the repository then maintains the code
  that turns the package into a shell,
  beside the language modules that devenv already provides.

## More Information

Revisit if the shell and the build of the game drift,
such as a library that one has and the other lacks.

- [devenv: languages](https://devenv.sh/languages/)
- [devenv: Rust](https://devenv.sh/languages/rust/)
- [devenv: scripts](https://devenv.sh/scripts/)
- [devenv: Git hooks](https://devenv.sh/git-hooks/)
- [devenv: treefmt](https://devenv.sh/integrations/treefmt/)
