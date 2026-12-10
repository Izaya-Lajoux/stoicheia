---
status: accepted
date: 2026-12-06
---

# Declare the hosts in the project repository

## Context and Problem Statement

The machines that develop the game are part of its build system:
their Nix settings and tools decide what they can build.
On NixOS, their configuration is code too.
Where does the configuration of each host live?

## Decision Drivers

- The hosts and the project use the same package set.
- A change to a host is versioned and reviewed
  like a change to the game.
- A host can be rebuilt from a clone of the repository.
- One repository to maintain.

## Considered Options

1. A mutable configuration on each host
2. A separate configuration repository
3. The project repository, with one directory per host

## Decision Outcome

Chosen option: "The project repository, with one directory per host",
because one lock file then pins the hosts and the project
to the same package set,
and one commit can change both.

### Consequences

- Good, because each host is versioned, locked
  and rebuildable from a clone.
- Good, because a host can report the commit that it was built from.
- Bad, because the game repository also carries
  the configuration of machines.
- Bad, because the hosts and the project upgrade together:
  the project cannot move to a new package set
  before every host can follow.

### Confirmation

Each host reports a commit of this repository
as the revision of its configuration.

## Pros and Cons of the Options

### A mutable configuration on each host

- Good, because it is the default of NixOS
  and needs no repository.
- Bad, because nothing versions it,
  and its package set follows the channels of the host,
  not a lock file.

### A separate configuration repository

- Good, because it keeps the configuration of machines
  out of the game repository,
  and lets the hosts and the project upgrade apart.
- Bad, because two lock files can pin two package sets,
  and a change across both needs two commits.

## More Information

Revisit if the hosts must serve several projects,
or need a release cycle apart from the project.

- [NixOS manual](https://nixos.org/manual/nixos/stable/)
- [Nix manual: `nix flake`](https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-flake)
