---
status: accepted
date: 2026-12-09
---

# Make Nix with devenv the boundary

## Context and Problem Statement

[ADR 0001](0001-make-nix-with-flakes-the-boundary.md)
made Nix with flakes the layer that every machine shares.
Above it, the repository then assembled by hand
what a development environment framework provides as modules:
the development shell, its scripts, the formatters, the Git hooks,
the checks and the configuration of the hosts.
Which layer does every machine share,
so that everything above it is declared once
and gives the same result everywhere?

## Decision Drivers

- Reproducibility: the same inputs give the same result
  on every machine, whatever state the machine starts from.
- Independence from the operating system and the editor.
- One declaration for development, checks, delivery and hosts.
- Every change can be rolled back.
- Upkeep within the reach of a single developer.

## Considered Options

1. Nix with flakes
2. Nix with devenv
3. Nix with devenv inside a flake

## Decision Outcome

Chosen option: "Nix with devenv",
because its modules declare the development shell, the formatters,
the Git hooks, the outputs and the hosts in one configuration,
under one lock file,
so the repository maintains configuration instead of assembly.

### Consequences

- Good, because tools, libraries, checks, packages
  and the configuration of NixOS hosts come from one lock file.
- Good, because each change to a host creates a new generation,
  and a rollback returns to an earlier one.
- Good, because a module of devenv replaces
  the code that the repository maintained for the same purpose.
- Bad, because devenv evaluates in impure mode:
  Nix no longer guarantees that a result depends only on
  the tracked files and the locked inputs.
  The sources of each build come from the tracked files only,
  so that guarantee rests on the repository, not on Nix.
- Bad, because every machine needs devenv on top of Nix,
  and its version must match the one that the configuration requires.
- Bad, because the project depends on devenv,
  a single framework with its own interface,
  in addition to the Nix language and ecosystem.
- Bad, because Nix does not run natively on Windows,
  so a Windows workstation still needs a Linux layer
  ([ADR 0002](0002-host-the-linux-layer-on-windows-with-nixos-in-wsl.md)).

### Confirmation

On a machine that only reaches the boundary,
`devenv build outputs` builds and verifies
everything that this repository declares.

## Pros and Cons of the Options

### Nix with flakes

- Good, because a flake evaluates in pure mode,
  so Nix itself guarantees that a result depends only on
  the files of the flake and its locked inputs.
- Good, because it needs nothing beyond Nix.
- Bad, because the shell, the scripts, the formatters, the Git hooks
  and the checks each need code of the repository,
  where a module would declare them.
- Bad, because flakes are an experimental feature of Nix.

### Nix with devenv inside a flake

- Good, because the lock file of the flake then pins every input.
- Bad, because the modules of devenv then need impure evaluation
  of the flake, which gives up the guarantee of flakes
  while keeping their machinery.

## More Information

Revisit if devenv evaluates in pure mode,
or if a change of devenv breaks the configuration without a migration path.

The options that [ADR 0001](0001-make-nix-with-flakes-the-boundary.md)
rejected beside Nix, such as Ansible, containers and mise,
stay rejected for the reasons it gives.

- [devenv](https://devenv.sh/)
- [devenv: inputs](https://devenv.sh/inputs/)
- [devenv: outputs](https://devenv.sh/outputs/)
- [devenv: machines](https://devenv.sh/machines/)
- [devenv: using with flakes](https://devenv.sh/guides/using-with-flakes/)
- [Nix manual: pure evaluation](https://nix.dev/manual/nix/stable/command-ref/conf-file#conf-pure-eval)
