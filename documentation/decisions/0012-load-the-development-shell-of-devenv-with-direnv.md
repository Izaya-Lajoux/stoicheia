---
status: accepted
date: 2026-12-09
---

# Load the development shell of devenv with direnv

## Context and Problem Statement

The development shell exists once, in the configuration of devenv
([ADR 0011](0011-declare-the-development-shell-with-the-modules-of-devenv.md)).
Terminals, editors, language servers and Git hooks
all need its environment,
and each of them starts its processes in its own way.
How does every tool get the environment of the development shell?

## Decision Drivers

- Every tool gets the environment that devenv declares,
  and nothing else defines it.
- Independence from the editor and the operating system.
- The environment follows the directory, without a manual step.

## Considered Options

1. Entering the shell by hand with `devenv shell`
2. direnv, with the integration that devenv provides
3. The shell hook of devenv
4. An integration of Nix specific to each editor

## Decision Outcome

Chosen option: "direnv, with the integration that devenv provides",
because terminals and most editors already integrate direnv,
so one file at the root of the repository
gives each of them the development shell of devenv.

### Consequences

- Good, because a terminal or an editor that integrates direnv
  gets the environment on entering the repository.
- Good, because devenv reloads the environment
  when a file that its evaluation reads changes.
- Bad, because direnv is one more tool above the boundary;
  `devenv shell` remains the way in without it.
- Bad, because devenv maintains its integration with direnv
  beside its own shell hook, and can drop one of the two.
- Bad, because each clone needs an explicit `direnv allow`,
  and again after each change to its configuration.

### Confirmation

After `direnv allow`, a command run in the repository
finds the toolchain that the toolchain file names.

## Pros and Cons of the Options

### Entering the shell by hand with `devenv shell`

- Good, because it needs nothing beyond the boundary.
- Bad, because an editor started outside that shell
  does not get the environment.

### The shell hook of devenv

- Good, because it needs nothing beyond the boundary
  and loads the environment on entering the directory.
- Bad, because it reaches the shells that it hooks into,
  not the editors that integrate direnv.

### An integration of Nix specific to each editor

- Good, because it needs no tool outside the editor.
- Bad, because each editor needs its own integration and settings,
  against the independence from the editor.

## More Information

Revisit if devenv drops its integration with direnv,
or if the editors in use support the shell hook of devenv.

- [direnv](https://direnv.net/)
- [direnv wiki: editor integration](https://github.com/direnv/direnv/wiki)
- [devenv: direnv](https://devenv.sh/integrations/direnv/)
