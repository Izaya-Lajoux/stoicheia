---
status: accepted
date: 2026-12-06
---

# Declare the Rust toolchain apart from the operating system

## Context and Problem Statement

The project is written in Rust.
Rust publishes a stable release every six weeks
and a nightly release every night,
while a NixOS release receives only conservative updates.
The project chooses its toolchain on its own schedule,
nightly releases included.
Which source provides the toolchain, and what declares it?

## Decision Drivers

- The project, not the release of the operating system,
  chooses the toolchain.
- Every machine gets the same toolchain, pinned by the lock file.
- One declaration that Nix and the tools outside Nix both read,
  such as rustup and editors.
- No manual step, such as a hash, when the toolchain changes.

## Considered Options

1. The toolchain of the operating system's package set
2. rustup, the upstream installer
3. The toolchain file, built by Nix through fenix
4. The toolchain file, built by Nix through rust-overlay

## Decision Outcome

Chosen option: "The toolchain file, built by Nix through rust-overlay",
because the standard toolchain file then declares the toolchain
for Nix, rustup and editors alike,
any upstream toolchain is available,
and a change needs no hash.

### Consequences

- Good, because one file chooses the toolchain
  of the development shell, the package and the formatters.
- Good, because the same file declares components and targets,
  such as the platform of another operating system.
- Bad, because the toolchain comes from the distribution server
  of the Rust project, not from the Nix binary cache:
  each machine downloads each toolchain once.
- Bad, because a toolchain newer than the index
  that the lock file pins
  needs that input updated first.

### Confirmation

In the development shell,
`rustc --version` reports the toolchain that the toolchain file names.

## Pros and Cons of the Options

### The toolchain of the operating system's package set

- Good, because the Nix binary cache serves it.
- Bad, because the release of the operating system
  chooses the version, and it offers no nightly release.
- Bad, because it ignores the toolchain file.

### rustup, the upstream installer

- Good, because it reads the toolchain file.
- Bad, because it installs the toolchain
  outside the Nix store and outside the lock file.

### The toolchain file, built by Nix through fenix

- Good, because it builds the same toolchain
  and also provides a nightly `rust-analyzer`.
- Bad, because in pure evaluation,
  each toolchain needs the hash of its manifest.

## More Information

Revisit if the package set of the operating system
follows each Rust release,
or if the project leaves Rust.

- [Rust book: how Rust is made and nightly Rust](https://doc.rust-lang.org/book/appendix-07-nightly-rust.html)
- [rustup book: the toolchain file](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file)
- [rust-overlay](https://github.com/oxalica/rust-overlay)
- [fenix](https://github.com/nix-community/fenix)
- [Nixpkgs manual: using community maintained Rust toolchains](https://nixos.org/manual/nixpkgs/stable/#using-community-maintained-rust-toolchains)
