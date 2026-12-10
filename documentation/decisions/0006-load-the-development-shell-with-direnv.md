---
status: superseded by ADR-0012
date: 2026-12-06
---

# Load the development shell with direnv

## Context and Problem Statement

The development shell exists once, in the flake.
Terminals, editors, language servers and Git hooks
all need its environment,
and each of them starts its processes in its own way.
How does every tool get the environment of the development shell?

## Decision Drivers

- Every tool gets the environment that the flake declares,
  and nothing else defines it.
- Independence from the editor and the operating system.
- The environment follows the directory, without a manual step.
- The environment stays usable offline
  and survives garbage collection.

## Considered Options

1. Entering the shell by hand with `nix develop`
2. direnv, with nix-direnv loading the development shell
3. An integration of Nix specific to each editor
4. The shell activation of a development environment framework,
   such as devenv

## Decision Outcome

Chosen option: "direnv, with nix-direnv loading the development shell",
because terminals and most editors already integrate direnv,
so one file at the root of the repository
gives each of them the development shell of the flake.

### Consequences

- Good, because a terminal or an editor that integrates direnv
  gets the environment on entering the repository.
- Good, because nix-direnv caches the environment
  and protects it from garbage collection.
- Bad, because direnv is one more tool above the boundary;
  `nix develop` remains the way in without it.
- Bad, because each clone needs an explicit `direnv allow`,
  and again after each change to its configuration.

### Confirmation

After `direnv allow`, a command run in the repository
finds the toolchain that the toolchain file names.

## Pros and Cons of the Options

### Entering the shell by hand with `nix develop`

- Good, because it needs nothing beyond the boundary.
- Bad, because an editor started outside that shell
  does not get the environment.

### An integration of Nix specific to each editor

- Good, because it needs no tool outside the editor.
- Bad, because each editor needs its own integration and settings,
  against the independence from the editor.

### The shell activation of a development environment framework

- Good, because it reloads the environment natively.
- Bad, because it requires that framework,
  which [ADR 0004](0004-derive-the-development-shell-from-the-build-of-the-project.md)
  rejects.

## More Information

Revisit if editors gain a common way
to load the development shell of a flake.

- [direnv](https://direnv.net/)
- [direnv wiki: editor integration](https://github.com/direnv/direnv/wiki)
- [nix-direnv](https://github.com/nix-community/nix-direnv)
- [NixOS manual: `programs.direnv.enable`](https://nixos.org/manual/nixos/stable/options.html#opt-programs.direnv.enable)
