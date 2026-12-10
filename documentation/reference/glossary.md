# Glossary

This page defines the terms that this repository gives
a meaning of its own.
Nix terms keep the meaning that the Nix and NixOS manuals give them.

| Term | Definition |
| --- | --- |
| Boundary | Layer that every machine shares: Nix, and devenv at the version that `devenv.yaml` requires. The repository declares everything above it. |
| Project record | Document that records the project's own work: decision, vision, specification, experiment report or architecture description. |
| Toolchain | Program of the repository in [`toolchain/`](../../toolchain) that runs the commands of the development shell, such as `check` and `build`. Distinct from the Rust toolchain, which `rust-toolchain.toml` names. |

## References

- [Nix manual: glossary](https://nix.dev/manual/nix/stable/glossary)
- [nix.dev glossary](https://nix.dev/reference/glossary)
- [Architectural decision records](https://adr.github.io/)
- [Diátaxis](https://diataxis.fr/)
