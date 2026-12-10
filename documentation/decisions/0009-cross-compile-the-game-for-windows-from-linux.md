---
status: accepted
date: 2026-12-06
---

# Cross-compile the game for Windows from Linux

## Context and Problem Statement

The game runs on Windows itself
([ADR 0002](0002-host-the-linux-layer-on-windows-with-nixos-in-wsl.md)),
while Nix builds everything else in the repository on Linux
([ADR 0001](0001-make-nix-with-flakes-the-boundary.md)).
Rust offers two families of Windows targets:
the MSVC targets link with the toolchain and libraries of Microsoft,
the GNU targets link with those of MinGW-w64.
Which family does the game ship for Windows, and where is it built?

## Decision Drivers

- The game for Windows comes from the same locked inputs
  as everything else.
- One command builds and verifies the game for every platform,
  on a workstation and in continuous integration.
- No machine needs a manual installation or a license to accept.
- The game for Windows can be tested without a Windows machine.

## Considered Options

1. A GNU target, cross-compiled from Linux by Nix
2. An MSVC target, cross-compiled from Linux
   with the libraries of Microsoft
3. An MSVC target, built on Windows outside Nix

## Decision Outcome

Chosen option: "A GNU target, cross-compiled from Linux by Nix",
because Nixpkgs provides the whole MinGW-w64 toolchain,
so the flake builds the game for Windows
from the same lock file and with the same command
as the game for Linux.

### Consequences

- Good, because any machine that reaches the boundary
  builds the game for Windows, continuous integration included.
- Good, because Wine runs the tests of the game for Windows
  on Linux, among the other checks.
- Bad, because libraries built with the toolchain of Microsoft
  are meant for the MSVC targets:
  a dependency that ships only such a library may not fit.
- Bad, because Wine is not Windows:
  a test that passes under Wine can still fail on Windows.

### Confirmation

`nix flake check` builds the game for Windows
and runs its tests under Wine.

## Pros and Cons of the Options

### An MSVC target, cross-compiled from Linux

- Good, because it uses the native interface of Windows,
  the one that libraries built with the toolchain of Microsoft expect.
- Bad, because the libraries of Microsoft come under their own license,
  outside Nixpkgs:
  each machine downloads them and accepts that license.

### An MSVC target, built on Windows outside Nix

- Good, because it is the toolchain
  that Microsoft itself provides for Windows.
- Bad, because it needs a Windows machine
  with that toolchain installed by hand,
  outside the boundary and outside the lock file.
- Bad, because it adds a second way to build the game,
  beside the one that builds it for Linux.

## More Information

Revisit if a dependency that the game needs
fits only the MSVC targets,
or if the game fails on Windows in a way that Wine hides.

Unverified: how graphics libraries behave with a GNU target.

- [rustc book: platform support](https://doc.rust-lang.org/nightly/rustc/platform-support.html)
- [rustup book: Windows, the MSVC and GNU interfaces](https://rust-lang.github.io/rustup/installation/windows.html)
- [Nixpkgs manual: cross-compilation](https://nixos.org/manual/nixpkgs/stable/#chap-cross)
- [crane: cross-compiling to Windows](https://crane.dev/examples/cross-windows.html)
- [MinGW-w64](https://www.mingw-w64.org/)
- [Wine wiki](https://gitlab.winehq.org/wine/wine/-/wikis/home)
- [xwin, which downloads the libraries of Microsoft](https://github.com/Jake-Shadle/xwin)
