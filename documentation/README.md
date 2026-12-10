# Development

## Boundary

Development requires a machine running Nix and devenv,
at the version that [`devenv.yaml`](../devenv.yaml) requires.
Above that boundary, everything that this repository declares
comes from the same locked inputs on every machine.
Only the way to reach the boundary depends on the host.
See [ADR 0010](decisions/0010-make-nix-with-devenv-the-boundary.md).

| Host | Guide |
| --- | --- |
| Windows | [Set up a Windows workstation](how-to-guides/set-up-a-windows-workstation.md) |

## Hosts

On NixOS, this repository also declares the host itself,
as a machine of devenv in [`nix/hosts.nix`](../nix/hosts.nix).
Each host has its configuration in a directory of [`hosts/`](../hosts).
See [ADR 0003](decisions/0003-declare-the-hosts-in-the-project-repository.md).

| Host | Configuration | Platform |
| --- | --- | --- |
| `workstation` | [`hosts/workstation/configuration.nix`](../hosts/workstation/configuration.nix) | NixOS in WSL |

## Commands

Run these commands in the repository root.
`direnv allow` and `devenv shell` load the development shell,
which holds the other commands.
Nix stays at the boundary: [`devenv.nix`](../devenv.nix)
declares the development shell and the hosts in [`nix/`](../nix).

| Command | Effect |
| --- | --- |
| `direnv allow` | Loads the development shell whenever a terminal or an editor enters the repository. Run it once per clone, and again after a change to [`.envrc`](../.envrc). |
| `devenv shell` | Starts the development shell without direnv. |
| `menu` | Lists the commands of the toolchain, `build` to `switch`, with their descriptions. |
| `build [ARTIFACT…] [--target TUPLE]… [--package NAME]… [--host NAME]… [--profile PROFILE]` | Builds artifacts and prints one path per line: `binaries` (the default) with Cargo, `documentation` with `cargo doc`, `licenses` with cargo-about, `hosts` with Nix. In `release` by default. |
| `run BINARY [--target TUPLE] [--profile PROFILE] [-- ARGUMENTS…]` | Builds a binary of the workspace and runs it with `cargo run`, for the machine itself by default; for Windows, under Wine. In `dev` by default. |
| `check [CHECK…] [--target TUPLE]… [--package NAME]… [--host NAME]… [--profile PROFILE] [--filter PATTERN]` | Runs the checks of the table below, all of them by default, to the end, and reports each one. |
| `fix [CHECK…] [--target TUPLE]… [--package NAME]… [--allow-dirty]` | Applies the fix of each check named that has one, then runs those checks again. Refuses a repository with uncommitted changes, unless `--allow-dirty`. |
| `bench [BENCHMARK…] [--target TUPLE] [--package NAME]… [--filter PATTERN] [--save-baseline NAME \| --baseline NAME]` | Measures the benchmarks of the workspace, in Cargo's `bench` profile. |
| `switch HOST` | Builds a host of the [Hosts](#hosts) table and activates it, as `nixos-rebuild switch` does. Needs `sudo`. |
| `bacon` | Runs `cargo check` again at each change of a file, and shows its errors. |

A name of the form `group.member` chooses a subject;
the name of a group chooses all of its members.
An option splits the subjects that depend on it into one job each:
`--target` takes `x86_64-unknown-linux-gnu` or `x86_64-pc-windows-gnu`,
all of them by default.
An option that no subject chosen accepts is an error.
Each job runs its tool in the development shell,
on the files of the repository; Cargo links for Windows
with MinGW and runs its tests under Wine.
The exit code is 0 when every job succeeds, 1 when one fails,
2 for a wrong argument, or when the toolchain cannot read the repository,
such as outside the development shell.
The results go to the standard output:
the report of `check` and `fix`, the paths of `build`.
The progress goes to the standard error,
with what the tools of a failed job printed.
The artifacts leave out the packages of `toolchain`.

| Check | Tool | One job per | Fix |
| --- | --- | --- | --- |
| `format.editorconfig` | editorconfig-checker, on the rules of [`.editorconfig`](../.editorconfig) | | |
| `format.line-endings` | dos2unix | | rewrites the files |
| `format.markdown` | markdownlint-cli2 | | fixes what it can |
| `format.nix` | nixfmt | | rewrites the files |
| `format.rust` | rustfmt | | rewrites the files |
| `format.toml` | taplo | | rewrites the files |
| `lints.rust` | Clippy | target | applies its suggestions |
| `lints.documentation` | rustdoc | target | |
| `lints.nix` | statix, deadnix | | `statix fix`, `deadnix --edit` |
| `lints.shell` | ShellCheck | | |
| `lints.spelling` | typos, as [`typos.toml`](../typos.toml) sets | | corrects the words |
| `lints.workflows` | actionlint, then zizmor offline, as [`zizmor.yml`](../.github/zizmor.yml) sets | | the safe fixes of zizmor |
| `dependencies.advisories` | cargo-audit, against the advisory database of `devenv.lock`, as [`audit.toml`](../.cargo/audit.toml) sets | | |
| `dependencies.bans`, `.licenses`, `.sources` | cargo-deny, as [`deny.toml`](../deny.toml) sets | | |
| `dependencies.unused` | cargo-machete | | removes them from `Cargo.toml` |
| `documents.links` | lychee, offline, as [`lychee.toml`](../lychee.toml) sets | | |
| `tests.unit`, `.integration` | cargo-nextest, under Wine for Windows | target | |
| `tests.documentation` | `cargo test --doc`, which nextest does not run | target | |
| `tests.hosts` | Nix, which builds the system of the host, as `nixos-rebuild build` does | host | |

Each command of the development shell prints its usage with `--help`
and runs from any directory of the repository.
The toolchain behind them lives in [`toolchain`](../toolchain),
and Cargo builds it on first use.
The development shell also holds the Rust toolchain,
the tools of these commands and the Git hooks.
A commit fails if the formatters change a staged file,
if it adds a large file, a secret
or a name that differs from another only in case,
or if its message does not follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
A push fails if `check` fails.
[`rust-toolchain.toml`](../rust-toolchain.toml) names the Rust toolchain.

Continuous integration runs in the development shell,
with the workflows of [`.github/workflows`](../.github/workflows):

| Workflow | When | What |
| --- | --- | --- |
| [`check.yml`](../.github/workflows/check.yml) | Each pull request | `check`, then `build` |
| [`advisories.yml`](../.github/workflows/advisories.yml) | Each day | cargo-audit, against the latest advisory database |
| [`update.yml`](../.github/workflows/update.yml) | Each week | `devenv update`, then a pull request, which `check.yml` checks once its run is approved |

`gh run list` lists the runs of the workflows;
`gh run view RUN --log-failed` prints the log
of the steps that failed, once `gh auth login` has signed in.

Dependabot proposes the updates of the crates and the actions,
as [`dependabot.yml`](../.github/dependabot.yml) sets.
See [ADR 0005](decisions/0005-declare-the-rust-toolchain-apart-from-the-operating-system.md),
[ADR 0008](decisions/0008-build-with-a-dated-nightly-rust-toolchain.md),
[ADR 0009](decisions/0009-cross-compile-the-game-for-windows-from-linux.md),
[ADR 0011](decisions/0011-declare-the-development-shell-with-the-modules-of-devenv.md),
[ADR 0012](decisions/0012-load-the-development-shell-of-devenv-with-direnv.md)
and [ADR 0013](decisions/0013-build-and-check-with-a-toolchain-written-in-rust.md).

## Documentation map

This documentation follows [Diátaxis](https://diataxis.fr/)
and keeps project records beside it.
See [ADR 0000](decisions/0000-separate-living-documentation-from-project-records.md).

| Kind | Directory | Format |
| --- | --- | --- |
| How-to guides (Diátaxis) | [how-to-guides](how-to-guides) | Diátaxis how-to guide |
| Reference (Diátaxis) | [reference](reference) | Diátaxis reference |
| Decisions (project record) | [decisions](decisions) | MADR |
