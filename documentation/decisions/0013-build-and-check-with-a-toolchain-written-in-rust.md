---
status: accepted
date: 2026-12-10
---

# Build and check with a toolchain written in Rust

## Context and Problem Statement

[ADR 0007](0007-build-the-rust-code-with-crane.md)
made crane turn the Rust code into Nix derivations,
and each check became a derivation of its own.
Nix then held the build of the game, its checks,
and the commands that ran them.
A developer who changes one line waits for a derivation,
reads the log of Nix rather than the one of the tool,
and needs the Nix language to change how a check runs.
Which layer builds the game and runs its checks,
on a workstation and in continuous integration?

## Decision Drivers

- Nix stays at the edge of the project:
  it provides the tools and declares the hosts, and nothing more.
- A change to the code rebuilds only what it changes.
- The same commands, with the same names,
  on a workstation and in continuous integration.
- One run of the checks goes to the end
  and reports each failure as a command that runs it alone.
- The code that runs the checks is tested like the code of the game.
- Upkeep within the reach of a single developer,
  in the language of the project.

## Considered Options

1. Nix derivations, built with crane
2. A task runner that calls the tools of the development shell
3. A program of the workspace, in Rust,
   that calls the tools of the development shell

## Decision Outcome

Chosen option: "A program of the workspace, in Rust,
that calls the tools of the development shell",
because Cargo then rebuilds only what changed,
each tool prints its own log,
and the rules of the commands live in tested Rust code
rather than in the Nix language.
That program is the toolchain
of the [glossary](../reference/glossary.md).

### Consequences

- Good, because Cargo builds incrementally,
  so a check after a small change takes seconds.
- Good, because one program gives every command
  the same verbs, subjects and options,
  and the same report.
- Good, because its rules have tests,
  and its ports keep the tools replaceable one by one.
- Good, because crane and its input leave the repository.
- Bad, because a result now depends on the state of the workstation:
  the files of the working tree, untracked ones included,
  and what Cargo left in its target directory.
  Continuous integration, from a clean checkout,
  stays the reference.
- Bad, because Nix no longer caches the result of a check:
  each run of a check runs its tool again.
- Bad, because the program is code of the repository to maintain,
  beside the game.

### Confirmation

`check` runs every check and fails if one fails,
on a workstation and in continuous integration,
and the tests of `toolchain/` cover its rules.

## Pros and Cons of the Options

### Nix derivations, built with crane

- Good, because each result depends only on
  the tracked files and the locked inputs,
  and Nix caches it.
- Bad, because a change rebuilds whole derivations,
  and the dependencies form one block
  ([ADR 0007](0007-build-the-rust-code-with-crane.md)).
- Bad, because each check and each command
  needs code in the Nix language.

### A task runner that calls the tools of the development shell

- Good, because a task runner such as just
  needs one file and no compilation.
- Bad, because its language has no types and no tests,
  so the rules of the commands grow untested.
- Bad, because a run that goes to the end
  and reports each failure needs code that it does not provide.

## More Information

This decision supersedes
[ADR 0007](0007-build-the-rust-code-with-crane.md).
[ADR 0009](0009-cross-compile-the-game-for-windows-from-linux.md)
keeps its target:
Cargo cross-compiles the game for Windows
with the linker of MinGW-w64 that the development shell provides,
and runs its tests under Wine.
The hosts stay a Nix output
([ADR 0010](0010-make-nix-with-devenv-the-boundary.md)).

Revisit if the results of the workstation
and of continuous integration diverge,
or if the checks take long enough
that a cache of their results matters.

- [cargo-xtask, the pattern of a program of the workspace](https://github.com/matklad/cargo-xtask)
- [Cargo book: build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html)
- [Hexagonal architecture](https://alistair.cockburn.us/hexagonal-architecture)
- [just](https://just.systems/)
- [crane](https://crane.dev/)
