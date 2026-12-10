---
status: superseded by ADR-0010
date: 2026-12-06
---

# Make Nix with flakes the boundary

## Context and Problem Statement

Khôra will be developed, checked and delivered for years,
on machines that change:
workstations, continuous integration, hosted workspaces.
Neither the operating system nor the editor of a workstation is settled.
Which layer can every machine share,
so that everything above it is declared once
and gives the same result everywhere?

## Decision Drivers

- Reproducibility: the same inputs give the same result
  on every machine, whatever state the machine starts from.
- Independence from the operating system and the editor.
- One declaration for development, checks and delivery.
- Every change can be rolled back.
- Upkeep within the reach of a single developer.

## Considered Options

1. Configuration management, such as Ansible
2. Containers, such as Dev Containers
3. Version managers for each tool, such as mise
4. Nix with flakes

## Decision Outcome

Chosen option: "Nix with flakes",
because a flake evaluates in pure evaluation mode:
what Nix builds depends only on the files of the flake
and on the inputs that its lock file pins,
whatever state the machine starts from.

### Consequences

- Good, because tools, libraries, checks, packages
  and the configuration of NixOS hosts come from one lock file.
- Good, because each change creates a new generation,
  and a rollback returns to an earlier one.
- Bad, because flakes are an experimental feature of Nix,
  and their interface can change.
- Bad, because the project depends on the Nix language and ecosystem,
  which few developers know.
- Bad, because Nix does not run natively on Windows,
  so a Windows workstation needs a Linux layer
  ([ADR 0002](0002-host-the-linux-layer-on-windows-with-nixos-in-wsl.md)).

### Confirmation

On a machine that only reaches the boundary,
`nix flake check` builds and verifies
everything that this repository declares.

## Pros and Cons of the Options

### Configuration management, such as Ansible

- Good, because it configures machines that Nix cannot reach,
  such as Windows itself and network devices.
- Bad, because it converges an existing system
  through tasks specific to each operating system:
  the result depends on the state that the machine starts from.
- Bad, because it has no built-in rollback.

### Containers, such as Dev Containers

- Good, because many editors and hosted workspaces support them.
- Bad, because they need a container engine,
  and they describe neither the machine nor the delivery.

### Version managers for each tool, such as mise

- Good, because each tool comes from its upstream releases,
  with little to learn.
- Bad, because they pin the tools,
  not the libraries and the system beneath them.

## More Information

Revisit if Nix removes or breaks flakes without a migration path.

- [nix.dev glossary](https://nix.dev/reference/glossary)
- [Nix manual: experimental features](https://nix.dev/manual/nix/stable/development/experimental-features)
- [Nix manual: supported platforms](https://nix.dev/manual/nix/stable/installation/supported-platforms)
- [NixOS Wiki: Flakes](https://wiki.nixos.org/wiki/Flakes)
- [Ansible documentation](https://docs.ansible.com/)
- [Development Containers specification](https://containers.dev/)
- [mise documentation](https://mise.jdx.dev/)
