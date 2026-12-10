---
status: accepted
date: 2026-12-06
---

# Host the Linux layer on Windows with NixOS in WSL

## Context and Problem Statement

A Windows workstation keeps Windows as its operating system.
Nix needs Linux.
Which Linux layer reaches the boundary on a Windows workstation?

## Decision Drivers

- The whole Linux layer is declared as code,
  like the project above it.
- Windows keeps running: switching systems needs no reboot.
- The layer can be destroyed and rebuilt from the repository.
- The game can use the full power of the GPU.

## Considered Options

1. A mainstream distribution in WSL, with Nix installed on it
2. NixOS in WSL
3. NixOS in a virtual machine, such as Hyper-V
4. NixOS on bare metal, beside Windows

## Decision Outcome

Chosen option: "NixOS in WSL",
because the Nix language then declares the whole Linux layer,
from the distribution to the project,
while Windows keeps running.

### Consequences

- Good, because the Linux layer is code:
  a new workstation rebuilds it from the repository.
- Good, because Windows and Linux run side by side and share files.
- Bad, because Linux in WSL reaches the GPU through a virtual GPU,
  so the game runs on Windows itself,
  and its Windows build needs a decision of its own.
- Bad, because it depends on NixOS-WSL, a community project
  whose releases follow the releases of NixOS with a delay.

### Confirmation

A NixOS-WSL distribution becomes a host of this repository
with the steps of the Windows workstation guide alone.

## Pros and Cons of the Options

### A mainstream distribution in WSL, with Nix installed on it

- Good, because it adds Nix to a distribution
  that many tools target.
- Bad, because the distribution itself stays outside Nix:
  its own package manager installs its packages and services.

### NixOS in a virtual machine, such as Hyper-V

- Good, because the virtual machine runs apart from Windows
  and supports checkpoints.
- Bad, because it adds a machine to manage beside Windows:
  memory, disk and network.

### NixOS on bare metal, beside Windows

- Good, because Linux then has direct access to the GPU.
- Bad, because switching between Windows and Linux needs a reboot.

## More Information

Revisit if the game must run on Linux with direct access to the GPU:
a new decision then adds NixOS on bare metal.

Unverified: how far graphics performance in WSL
falls behind Windows on the same GPU.

- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
- [WSL: run Linux GUI apps, on the virtual GPU](https://learn.microsoft.com/en-us/windows/wsl/tutorials/gui-apps)
- [Nix manual: supported platforms](https://nix.dev/manual/nix/stable/installation/supported-platforms)
- [Hyper-V checkpoints](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/checkpoints)
