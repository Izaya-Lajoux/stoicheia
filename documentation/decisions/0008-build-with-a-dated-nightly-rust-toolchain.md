---
status: accepted
date: 2026-12-06
---

# Build with a dated nightly Rust toolchain

## Context and Problem Statement

Rust ships through a release train with three channels.
A change lands on the nightly channel first,
reaches the beta channel at the next branch point,
and reaches the stable channel one release cycle later.
An unstable feature stays on the nightly channel
until the Rust project stabilizes it.
The project wants each new feature
of the language, the standard library and the tools
as soon as it exists.
Which channel does the toolchain follow,
and how does every machine get the same toolchain from it?

## Decision Drivers

- New features of the language, the standard library and the tools
  reach the project as soon as they land upstream,
  unstable features included.
- Every machine, every check and every editor
  uses the same toolchain
  ([ADR 0005](0005-declare-the-rust-toolchain-apart-from-the-operating-system.md)).
- A move to a newer toolchain is a deliberate change,
  which `nix flake check` verifies like any other.

## Considered Options

1. The stable channel
2. The beta channel
3. The nightly channel, without a date
4. The nightly channel, pinned to a date

## Decision Outcome

Chosen option: "The nightly channel, pinned to a date",
because it gives the project each feature as soon as it lands,
unstable features included,
while the date keeps the toolchain identical
for Nix, rustup and editors.

### Consequences

- Good, because a new feature reaches the project
  one to two release cycles before the stable channel delivers it.
- Good, because unstable features are available
  behind their feature gates.
- Good, because a move to a newer toolchain
  is a one-line change that `nix flake check` verifies.
- Neutral, because the project gets new features
  when the date moves, not on its own.
- Bad, because a nightly toolchain carries no stability guarantee:
  a newer date can break the build,
  or rename and remove Clippy lints that `Cargo.toml` configures.
- Bad, because code that enables an unstable feature
  ties the project to the nightly channel:
  the feature can change or disappear,
  and a return to the stable channel means removing it first.
- Bad, because some nightly toolchains lack a component,
  such as Clippy:
  a date qualifies only if it ships every component
  that the toolchain file lists.

### Confirmation

The toolchain file,
[`rust-toolchain.toml`](../../rust-toolchain.toml),
names the nightly channel with a date,
and `rustc --version` in the development shell
reports that nightly toolchain.

## Pros and Cons of the Options

### The stable channel

- Good, because each release carries the stability guarantee
  of the Rust project, and the whole ecosystem supports it.
- Bad, because a new feature arrives
  one to two release cycles after it lands,
  and unstable features never arrive.

### The beta channel

- Good, because it previews the next stable release.
- Bad, because it delays each feature by up to one release cycle,
  without the stability guarantee of the stable channel,
  and it offers no unstable feature.

### The nightly channel, without a date

- Good, because each update brings the latest nightly toolchain.
- Bad, because Nix resolves the channel from its locked index
  while rustup resolves it from its last update:
  Nix and the editors can build with different toolchains.

## More Information

Revisit if the project must ship on a platform
that requires a stable toolchain,
or if moving the date forward
costs more than the features it brings.

- [Rust book: how Rust is made and nightly Rust](https://doc.rust-lang.org/book/appendix-07-nightly-rust.html)
- [rustup book: channels](https://rust-lang.github.io/rustup/concepts/channels.html)
- [rustup components history](https://rust-lang.github.io/rustup-components-history/)
- [The Unstable Book](https://doc.rust-lang.org/nightly/unstable-book/)
