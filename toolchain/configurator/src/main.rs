//! The toolchain of the repository, with the tools of the development shell, Git and the terminal,
//! behind its command line.
//! The scripts of the development shell run it: nix/development.nix.

use serde_json::Value;
use std::path::Path;
use std::process::{Command, ExitCode};
use toolchain_application::{CargoTarget, Repository, Toolchain};
use toolchain_driven_adapter_for_executing_jobs_development_shell::DevelopmentShell;
use toolchain_driven_adapter_for_inspecting_changes_git::Git;
use toolchain_driven_adapter_for_reporting_progress_terminal::Terminal;

/// Where the packages of the project live; the others, under toolchain/, are tools of the repository.
const PROJECT: &str = "source";

fn main() -> ExitCode {
    let (repository, toolchain_packages) = match repository() {
        Ok(found) => found,
        // No job ran, so not 1, which means that one failed: 2, as for a wrong argument.
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    let toolchain = Toolchain::new(
        DevelopmentShell::new(toolchain_packages),
        Git,
        Terminal::default(),
        repository,
    );
    // The verb comes first, in place of the name of the binary.
    toolchain_driving_adapter_for_operating_repository_command_line::run(
        &toolchain,
        std::env::args().skip(1),
    )
}

/// The targets and the hosts that nix/development.nix declares, and the workspace as Cargo reads
/// it; with the packages of the toolchain.
fn repository() -> Result<(Repository, Vec<String>), String> {
    let variable = |name: &str| {
        std::env::var(name)
            .map_err(|error| format!("{name}: {error}; run it from the development shell"))
    };
    let words = |value: String| {
        value
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let metadata = workspace_metadata()?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata lists no packages")?;
    let mut repository = Repository {
        targets: words(variable("TOOLCHAIN_TARGETS")?),
        host_target: variable("TOOLCHAIN_HOST_TARGET")?,
        packages: Vec::new(),
        binaries: Vec::new(),
        benchmarks: Vec::new(),
        hosts: words(variable("TOOLCHAIN_HOSTS")?),
    };
    let project = Path::new(metadata["workspace_root"].as_str().unwrap_or_default()).join(PROJECT);
    let mut toolchain_packages = Vec::new();
    for package in packages {
        let name = package["name"].as_str().unwrap_or_default().to_owned();
        let of_project = package["manifest_path"]
            .as_str()
            .is_some_and(|manifest| Path::new(manifest).starts_with(&project));
        if !of_project {
            toolchain_packages.push(name.clone());
        }
        for target in package["targets"].as_array().into_iter().flatten() {
            let kinds = target["kind"].as_array().into_iter().flatten();
            let cargo_target = CargoTarget {
                name: target["name"].as_str().unwrap_or_default().to_owned(),
                package: name.clone(),
            };
            for kind in kinds {
                match kind.as_str() {
                    Some("bin") if of_project => {
                        repository.binaries.push(cargo_target.clone());
                    }
                    Some("bench") => repository.benchmarks.push(cargo_target.clone()),
                    _ => {}
                }
            }
        }
        repository.packages.push(name);
    }
    Ok((repository, toolchain_packages))
}

/// The packages of the workspace and their targets: <https://doc.rust-lang.org/cargo/commands/cargo-metadata.html>
fn workspace_metadata() -> Result<Value, String> {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--locked",
            "--offline",
        ])
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cargo metadata: {error}"))
}
