//! Executes jobs with the tools that the development shell provides: Cargo and the tools of
//! each check, on the files of the repository; Nix only for the hosts, which it declares.
//! nix/development.nix provides each tool, and the linker and the runner for Windows.
//! What the tools print becomes the log of the job; a program that run or bench starts, and
//! sudo, which may ask for a password, print to the terminal themselves.

use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use toolchain_driven_port_for_executing_jobs::{
    Baseline, ForExecutingJobs, Job, Outcome, Profile, Verb,
};

/// Runs every command from the root of the repository, where the scripts of the shell start it.
#[derive(Clone, Debug, Default)]
pub struct DevelopmentShell {
    /// The packages of the toolchain: tools of the repository, not artifacts of the project.
    toolchain_packages: Vec<String>,
}

impl DevelopmentShell {
    pub fn new(toolchain_packages: Vec<String>) -> Self {
        Self { toolchain_packages }
    }

    /// Leaves the toolchain out of an artifact of the whole workspace.
    fn exclude_toolchain(&self, command: &mut Command, job: &Job) {
        if job.package.is_none() {
            for package in &self.toolchain_packages {
                command.args(["--exclude", package]);
            }
        }
    }
}

impl ForExecutingJobs for DevelopmentShell {
    fn execute(&self, job: &Job) -> Outcome {
        match (job.verb, job.subject.as_str()) {
            (Verb::Build, "binaries") => {
                let mut command = cargo("build", job, ["--message-format=json-render-diagnostics"]);
                self.exclude_toolchain(&mut command, job);
                build_binaries(command)
            }
            (Verb::Build, "documentation") => {
                let mut command = cargo("doc", job, ["--no-deps"]);
                self.exclude_toolchain(&mut command, job);
                with_artifact(captured(vec![command]), &target_directory().join("doc"))
            }
            (Verb::Build, "licenses") => {
                let page = target_directory().join("licenses.html");
                // --frozen keeps cargo-about off the network; --fail stops on a license that it
                // cannot read. about.toml and about.hbs set the rest.
                let mut command = tool(
                    "cargo",
                    ["about", "generate", "about.hbs", "--frozen", "--fail"],
                );
                command.arg("--output-file").arg(&page);
                with_artifact(captured(vec![fetch(), command]), &page)
            }
            (Verb::Build, "hosts") => {
                let (outcome, system) = build_host(job);
                match system {
                    Some(system) => with_artifact(outcome, Path::new(&system)),
                    None => outcome,
                }
            }
            (Verb::Check, "tests.hosts") => build_host(job).0,
            (Verb::Switch, _) => switch(job),
            (Verb::Check, subject) if subject.starts_with("format.") => check_format(job),
            _ => match commands(job) {
                // What the binary or the benchmark prints is the result of run and bench.
                Ok(mut commands) if matches!(job.verb, Verb::Run | Verb::Bench) => Outcome {
                    succeeded: commands.iter_mut().all(succeeds),
                    ..Outcome::default()
                },
                Ok(commands) => captured(commands),
                Err(log) => Outcome {
                    log,
                    ..Outcome::default()
                },
            },
        }
    }
}

/// Runs the commands in order until one fails, with what they print as the log.
fn captured(commands: Vec<Command>) -> Outcome {
    let mut log = String::new();
    for command in commands {
        let succeeded = capture(command, &mut log);
        if !succeeded {
            return Outcome {
                succeeded,
                artifacts: Vec::new(),
                log,
            };
        }
    }
    Outcome {
        succeeded: true,
        artifacts: Vec::new(),
        log,
    }
}

/// Runs the command with its standard output and error on one pipe, so that the log keeps
/// their order, and appends what it prints to the log.
fn capture(mut command: Command, log: &mut String) -> bool {
    let program = command.get_program().to_string_lossy().into_owned();
    unattended(&mut command);
    let run = || -> std::io::Result<bool> {
        let (mut reader, writer) = std::io::pipe()?;
        command.stdout(writer.try_clone()?).stderr(writer);
        let mut child = command.spawn()?;
        // The pipe ends only once no process holds its writer, the command included.
        drop(command);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        log.push_str(&String::from_utf8_lossy(&bytes));
        Ok(child.wait()?.success())
    };
    run().unwrap_or_else(|error| {
        log.push_str(&format!("{program}: {error}\n"));
        false
    })
}

/// A job whose output the toolchain captures runs unattended: it reads no input, so a tool that
/// would wait for some fails at once instead of hanging behind the progress line.
/// Cargo colors its log, although it writes to a pipe: the reporter keeps the colors for a
/// terminal and removes them elsewhere. Other tools choose for themselves.
fn unattended(command: &mut Command) {
    command
        .stdin(Stdio::null())
        .env("CARGO_TERM_COLOR", "always");
}

/// The outcome, with the path of what it built when it succeeded.
fn with_artifact(outcome: Outcome, path: &Path) -> Outcome {
    let artifacts = if outcome.succeeded {
        vec![path.display().to_string()]
    } else {
        Vec::new()
    };
    Outcome {
        artifacts,
        ..outcome
    }
}

/// Builds the binaries, with the path of each one, as Cargo reports them:
/// <https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages>
fn build_binaries(mut command: Command) -> Outcome {
    unattended(&mut command);
    match command.output() {
        Ok(output) => Outcome {
            succeeded: output.status.success(),
            artifacts: String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|message| message["executable"].as_str().map(str::to_owned))
                .collect(),
            log: String::from_utf8_lossy(&output.stderr).into_owned(),
        },
        Err(error) => Outcome {
            log: format!("cargo: {error}\n"),
            ..Outcome::default()
        },
    }
}

/// Builds the system of a host, and returns its store path with the outcome.
fn build_host(job: &Job) -> (Outcome, Option<String>) {
    let output = format!(
        "outputs.hosts.{}",
        job.host.as_deref().unwrap_or(&job.subject)
    );
    let mut command = Command::new("devenv");
    command.args(["build", &output]);
    unattended(&mut command);
    let result = match command.output() {
        Ok(result) => result,
        Err(error) => {
            return (
                Outcome {
                    log: format!("devenv: {error}\n"),
                    ..Outcome::default()
                },
                None,
            );
        }
    };
    let mut log = String::from_utf8_lossy(&result.stderr).into_owned();
    // devenv prints a JSON object: the store path of each attribute, by name.
    let system = serde_json::from_slice::<Value>(&result.stdout)
        .ok()
        .and_then(|paths| paths[&output].as_str().map(str::to_owned));
    if system.is_none() {
        log.push_str(&format!("devenv: no store path for {output}\n"));
    }
    let succeeded = result.status.success() && system.is_some();
    (
        Outcome {
            succeeded,
            artifacts: Vec::new(),
            log,
        },
        system.filter(|_| succeeded),
    )
}

/// The two steps of nixos-rebuild switch:
/// <https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/ni/nixos-rebuild-ng/nixos-rebuild.8.scd>
fn switch(job: &Job) -> Outcome {
    let (outcome, system) = build_host(job);
    let Some(system) = system else {
        return outcome;
    };
    let profile = [
        "nix-env",
        "--profile",
        "/nix/var/nix/profiles/system",
        "--set",
        &system,
    ];
    let activation = [
        format!("{system}/bin/switch-to-configuration"),
        "switch".to_owned(),
    ];
    Outcome {
        succeeded: succeeds(Command::new("sudo").args(profile))
            && succeeds(Command::new("sudo").args(activation)),
        ..outcome
    }
}

/// Runs a formatter of treefmt.toml on a copy of the files of the repository, so that the
/// check changes nothing, and fails if the formatter changes one of them or reports an error.
fn check_format(job: &Job) -> Outcome {
    let formatter = job.subject.trim_start_matches("format.");
    let copy =
        std::env::temp_dir().join(format!("toolchain-{}-{}", job.subject, std::process::id()));
    // A copy that an interrupted run left behind, under the same process number, would add
    // files that the repository no longer holds.
    let _ = std::fs::remove_dir_all(&copy);
    let copied = repository_files(&[]).and_then(|files| {
        files
            .into_iter()
            .try_for_each(|file| {
                let destination = copy.join(&file);
                std::fs::create_dir_all(destination.parent().unwrap_or(&copy))?;
                std::fs::copy(&file, destination).map(|_| ())
            })
            .map_err(|error| format!("{}: {error}\n", copy.display()))
    });
    let outcome = match copied {
        Ok(()) => {
            let mut command = tool(
                "treefmt",
                ["--no-cache", "--fail-on-change", "--formatters", formatter],
            );
            command.current_dir(&copy);
            captured(vec![command])
        }
        Err(log) => Outcome {
            log,
            ..Outcome::default()
        },
    };
    let _ = std::fs::remove_dir_all(&copy);
    outcome
}

/// The commands of a job, run in order until one fails; or why there are none, as the log.
fn commands(job: &Job) -> Result<Vec<Command>, String> {
    let filter = |mut command: Command| {
        command.arg("--");
        command.args(&job.filter);
        command
    };
    let commands = match (job.verb, job.subject.as_str()) {
        (Verb::Check, "lints.rust") => vec![cargo(
            "clippy",
            job,
            ["--all-targets", "--", "--deny", "warnings"],
        )],
        (Verb::Check, "lints.documentation") => {
            let mut command = cargo("doc", job, ["--no-deps"]);
            command.env("RUSTDOCFLAGS", "--deny warnings");
            vec![command]
        }
        // statix takes one path at a time. Both take the files of the repository, not .devenv
        // or target.
        (Verb::Check, "lints.nix") => nix_lints("check", "--fail")?,
        // Every file that Bash runs: those that end in .sh, and .envrc, which direnv runs.
        (Verb::Check, "lints.shell") => on(
            tool("shellcheck", ["--shell=bash"]),
            &repository_files(&["*.sh", ".envrc"])?,
        )
        .into_iter()
        .collect(),
        // --force-exclude: typos.toml excludes some files even when they are named:
        // https://github.com/crate-ci/typos/blob/master/docs/reference.md
        (Verb::Check, "lints.spelling") => {
            on(tool("typos", ["--force-exclude"]), &repository_files(&[])?)
                .into_iter()
                .collect()
        }
        // actionlint checks the syntax of the workflows, and the scripts of their steps with
        // ShellCheck; zizmor, their security, without the network: https://docs.zizmor.sh/
        (Verb::Check, "lints.workflows") => vec![
            Command::new("actionlint"),
            tool("zizmor", ["--offline", ".github"]),
        ],
        // Known vulnerabilities in Cargo.lock, against the database that devenv.lock pins.
        // Whether a crate is yanked, only the network can tell.
        (Verb::Check, "dependencies.advisories") => {
            let mut command = tool("cargo", ["audit", "--no-fetch", "--no-yanked", "--db"]);
            command.arg(std::env::var_os("ADVISORY_DATABASE").unwrap_or_default());
            vec![command]
        }
        (
            Verb::Check,
            subject @ ("dependencies.bans" | "dependencies.licenses" | "dependencies.sources"),
        ) => {
            vec![
                fetch(),
                tool(
                    "cargo",
                    [
                        "deny",
                        "--offline",
                        "check",
                        subject.trim_start_matches("dependencies."),
                    ],
                ),
            ]
        }
        (Verb::Check, "dependencies.unused") => vec![Command::new("cargo-machete")],
        // Links to the web need the network: `lychee .` checks them by hand.
        (Verb::Check, "documents.links") => {
            vec![tool("lychee", ["--offline", "--no-progress", "."])]
        }
        // nextest runs each test in a process of its own, and reports each one: https://nexte.st/
        // Like `cargo test`, it passes when no test matches the filter: --no-tests=pass.
        (Verb::Check, "tests.unit") => vec![nextest(job, ["--lib", "--bins"])],
        (Verb::Check, "tests.integration") => vec![nextest(job, ["--test", "*"])],
        // nextest does not run the examples of the documentation: https://nexte.st/docs/integrations/doctests/
        (Verb::Check, "tests.documentation") => vec![filter(cargo("test", job, ["--doc"]))],
        (Verb::Fix, "lints.rust") => {
            vec![cargo(
                "clippy",
                job,
                ["--fix", "--allow-dirty", "--allow-staged", "--all-targets"],
            )]
        }
        (Verb::Fix, "lints.nix") => nix_lints("fix", "--edit")?,
        (Verb::Fix, "lints.spelling") => on(
            tool("typos", ["--force-exclude", "--write-changes"]),
            &repository_files(&[])?,
        )
        .into_iter()
        .collect(),
        // The fixes that zizmor deems safe; actionlint fixes nothing.
        (Verb::Fix, "lints.workflows") => vec![tool("zizmor", ["--offline", "--fix", ".github"])],
        (Verb::Fix, "dependencies.unused") => vec![tool("cargo-machete", ["--fix"])],
        // treefmt.toml names each formatter as the member of the format group.
        (Verb::Fix, subject) if subject.starts_with("format.") => {
            vec![tool(
                "treefmt",
                ["--formatters", subject.trim_start_matches("format.")],
            )]
        }
        (Verb::Bench, benchmark) => {
            let mut command = cargo("bench", job, ["--bench", benchmark, "--"]);
            command.args(&job.filter);
            match &job.baseline {
                Some(Baseline::Save(name)) => command.args(["--save-baseline", name]),
                Some(Baseline::Compare(name)) => command.args(["--baseline", name]),
                None => &mut command,
            };
            vec![command]
        }
        (Verb::Run, binary) => {
            let mut command = cargo("run", job, ["--bin", binary, "--"]);
            command.args(&job.arguments);
            vec![command]
        }
        _ => {
            return Err(format!(
                "no command for {:?} {}: the catalog of the application and this adapter disagree\n",
                job.verb, job.subject
            ));
        }
    };
    Ok(commands)
}

/// A Cargo command for the target, profile and package of the job, or for the whole workspace.
fn cargo<'argument>(
    subcommand: &str,
    job: &Job,
    arguments: impl IntoIterator<Item = &'argument str>,
) -> Command {
    cargo_with(&[subcommand], "--profile", job, arguments)
}

/// The tests of the job with nextest, the filter as its own filter rather than after `--`.
/// nextest keeps --profile for its own profiles, and takes the profile of Cargo as
/// --cargo-profile: <https://nexte.st/docs/configuration/#profiles>
fn nextest<'argument>(job: &Job, arguments: impl IntoIterator<Item = &'argument str>) -> Command {
    let mut command = cargo_with(&["nextest", "run"], "--cargo-profile", job, arguments);
    command.arg("--no-tests=pass");
    command.args(&job.filter);
    command
}

fn cargo_with<'argument>(
    subcommand: &[&str],
    profile_option: &str,
    job: &Job,
    arguments: impl IntoIterator<Item = &'argument str>,
) -> Command {
    let mut command = Command::new("cargo");
    command.args(subcommand).arg("--locked");
    if let Some(target) = &job.target {
        command.args(["--target", target]);
    }
    if let Some(profile) = job.profile {
        command.args([profile_option, profile_name(profile)]);
    }
    match &job.package {
        Some(package) => command.args(["--package", package]),
        None => command.arg("--workspace"),
    };
    command.args(arguments);
    command
}

/// Downloads the crates that Cargo.lock pins, for a tool that reads them offline: on a machine
/// that never built the workspace, such as a runner of the workflows, they are not there yet.
/// --locked keeps Cargo.lock as it is: <https://doc.rust-lang.org/cargo/commands/cargo-fetch.html>
fn fetch() -> Command {
    tool("cargo", ["fetch", "--locked"])
}

fn tool<'argument>(program: &str, arguments: impl IntoIterator<Item = &'argument str>) -> Command {
    let mut command = Command::new(program);
    command.args(arguments);
    command
}

/// The files of the repository that exist: those that Git tracks, and the new ones that it does
/// not ignore, so that a file not yet added gets checked too; those that match one of the
/// patterns, or all of them for no pattern: <https://git-scm.com/docs/git-ls-files>
/// Without the list, the job fails, rather than pass on no file.
fn repository_files(patterns: &[&str]) -> Result<Vec<PathBuf>, String> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
        ])
        .args(patterns)
        .output()
        .map_err(|error| format!("git: {error}\n"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output
        .stdout
        .split(|&byte| byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| PathBuf::from(String::from_utf8_lossy(name).into_owned()))
        .filter(|path| path.is_file())
        .collect())
}

/// Where Cargo writes: <https://doc.rust-lang.org/cargo/reference/build-cache.html>
fn target_directory() -> PathBuf {
    let directory =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| PathBuf::from("target"), PathBuf::from);
    std::env::current_dir().map_or(directory.clone(), |root| root.join(directory))
}

fn profile_name(profile: Profile) -> &'static str {
    match profile {
        Profile::Dev => "dev",
        Profile::Release => "release",
    }
}

fn succeeds(command: &mut Command) -> bool {
    command
        .status()
        .inspect_err(|error| eprintln!("{}: {error}", command.get_program().to_string_lossy()))
        .is_ok_and(|status| status.success())
}

/// statix, then deadnix, on each Nix file of the repository: to check them, or to fix them.
fn nix_lints(statix: &str, deadnix: &str) -> Result<Vec<Command>, String> {
    let files = repository_files(&["*.nix"])?;
    let mut commands: Vec<Command> = files
        .iter()
        .filter_map(|file| on(tool("statix", [statix]), std::slice::from_ref(file)))
        .collect();
    commands.extend(on(tool("deadnix", [deadnix]), &files));
    Ok(commands)
}

/// The command, with the files as its last arguments; no command for no file, since a tool
/// given no file reads the whole directory instead. Each path starts with ./, so that a file
/// whose name starts with - never reads as an option.
fn on(mut command: Command, files: &[PathBuf]) -> Option<Command> {
    if files.is_empty() {
        return None;
    }
    command.args(files.iter().map(|file| Path::new(".").join(file)));
    Some(command)
}

#[cfg(test)]
mod tests {
    use super::on;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[test]
    fn no_file_makes_no_command() {
        assert!(on(Command::new("typos"), &[]).is_none());
    }

    #[test]
    fn a_file_never_reads_as_an_option() {
        let command = on(Command::new("shellcheck"), &[PathBuf::from("-x.sh")]).unwrap();
        let arguments: Vec<_> = command.get_args().collect();
        assert_eq!(arguments, [Path::new(".").join("-x.sh").as_os_str()]);
    }
}
