//! The command line of the toolchain: one command for each verb, such as `check lints --target …`.
//! The results go to the standard output, the progress and the diagnostics to the standard error.

use clap::error::ErrorKind;
use clap::{Args, CommandFactory, Parser, ValueEnum};
use std::process::ExitCode;
use toolchain_driving_port_for_operating_repository::{
    Baseline, ForOperatingRepository, Profile, Request, Verb,
};

/// Each verb is a command of its own: the first argument names it, as a multicall binary does.
/// <https://docs.rs/clap/latest/clap/struct.Command.html#method.multicall>
#[derive(Debug, Parser)]
#[command(multicall = true)]
enum Command {
    /// Builds artifacts, and prints the path of each one.
    Build {
        /// binaries (the default), documentation, hosts or licenses.
        #[arg(value_name = "ARTIFACT")]
        artifacts: Vec<String>,
        #[command(flatten)]
        targets: Targets,
        #[command(flatten)]
        packages: Packages,
        #[command(flatten)]
        hosts: Hosts,
        /// release by default.
        #[arg(long, value_enum)]
        profile: Option<ProfileName>,
    },
    /// Builds a binary of the workspace and runs it.
    Run {
        binary: String,
        /// The machine itself by default.
        #[arg(long, value_name = "TUPLE")]
        target: Option<String>,
        /// dev by default.
        #[arg(long, value_enum)]
        profile: Option<ProfileName>,
        /// What the binary receives.
        #[arg(last = true, value_name = "ARGUMENTS")]
        arguments: Vec<String>,
    },
    /// Runs checks to the end, and reports each failure.
    Check {
        /// A check, or a group of checks such as `lints`; all of them by default.
        #[arg(value_name = "CHECK")]
        checks: Vec<String>,
        #[command(flatten)]
        targets: Targets,
        #[command(flatten)]
        packages: Packages,
        #[command(flatten)]
        hosts: Hosts,
        /// dev by default.
        #[arg(long, value_enum)]
        profile: Option<ProfileName>,
        #[command(flatten)]
        filter: Filter,
    },
    /// Corrects what checks report, then runs those checks again.
    Fix {
        /// A check with a fix, or a group; all those with a fix by default.
        #[arg(value_name = "CHECK")]
        checks: Vec<String>,
        #[command(flatten)]
        targets: Targets,
        #[command(flatten)]
        packages: Packages,
        /// Changes the files even when the repository holds uncommitted changes.
        #[arg(long)]
        allow_dirty: bool,
    },
    /// Measures benchmarks.
    Bench {
        /// All of them by default.
        #[arg(value_name = "BENCHMARK")]
        benchmarks: Vec<String>,
        /// The machine itself by default.
        #[arg(long, value_name = "TUPLE")]
        target: Option<String>,
        #[command(flatten)]
        packages: Packages,
        #[command(flatten)]
        filter: Filter,
        /// Saves the measures under this name.
        #[arg(long, value_name = "NAME", conflicts_with = "baseline")]
        save_baseline: Option<String>,
        /// Compares the measures with those saved under this name.
        #[arg(long, value_name = "NAME")]
        baseline: Option<String>,
    },
    /// Builds a host, and activates it on the machine itself.
    Switch { host: String },
}

#[derive(Debug, Args)]
struct Targets {
    /// A target tuple, such as x86_64-pc-windows-gnu; all of them by default.
    #[arg(id = "target", long = "target", value_name = "TUPLE")]
    values: Vec<String>,
}

#[derive(Debug, Args)]
struct Packages {
    /// A package of the workspace; all of them by default.
    #[arg(id = "package", long = "package", value_name = "NAME")]
    values: Vec<String>,
}

#[derive(Debug, Args)]
struct Hosts {
    /// A host of the repository; all of them by default.
    #[arg(id = "host", long = "host", value_name = "NAME")]
    values: Vec<String>,
}

#[derive(Debug, Args)]
struct Filter {
    /// Runs only the cases whose name contains the pattern.
    #[arg(long = "filter", value_name = "PATTERN")]
    pattern: Option<String>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ProfileName {
    Dev,
    Release,
}

impl From<ProfileName> for Profile {
    fn from(profile: ProfileName) -> Self {
        match profile {
            ProfileName::Dev => Self::Dev,
            ProfileName::Release => Self::Release,
        }
    }
}

impl From<Command> for Request {
    fn from(command: Command) -> Self {
        match command {
            Command::Build {
                artifacts,
                targets,
                packages,
                hosts,
                profile,
            } => Self {
                subjects: artifacts,
                targets: targets.values,
                packages: packages.values,
                hosts: hosts.values,
                profile: profile.map(Profile::from),
                ..Self::new(Verb::Build)
            },
            Command::Run {
                binary,
                target,
                profile,
                arguments,
            } => Self {
                subjects: vec![binary],
                targets: target.into_iter().collect(),
                profile: profile.map(Profile::from),
                arguments,
                ..Self::new(Verb::Run)
            },
            Command::Check {
                checks,
                targets,
                packages,
                hosts,
                profile,
                filter,
            } => Self {
                subjects: checks,
                targets: targets.values,
                packages: packages.values,
                hosts: hosts.values,
                profile: profile.map(Profile::from),
                filter: filter.pattern,
                ..Self::new(Verb::Check)
            },
            Command::Fix {
                checks,
                targets,
                packages,
                allow_dirty,
            } => Self {
                subjects: checks,
                targets: targets.values,
                packages: packages.values,
                allow_dirty,
                ..Self::new(Verb::Fix)
            },
            Command::Bench {
                benchmarks,
                target,
                packages,
                filter,
                save_baseline,
                baseline,
            } => Self {
                subjects: benchmarks,
                targets: target.into_iter().collect(),
                packages: packages.values,
                filter: filter.pattern,
                baseline: save_baseline
                    .map(Baseline::Save)
                    .or(baseline.map(Baseline::Compare)),
                ..Self::new(Verb::Bench)
            },
            Command::Switch { host } => Self {
                subjects: vec![host],
                ..Self::new(Verb::Switch)
            },
        }
    }
}

/// Runs the command that the arguments name, the verb first, and returns its exit code:
/// 0 when every job succeeds, 1 when one fails, 2 for a usage error.
pub fn run(
    toolchain: &impl ForOperatingRepository,
    arguments: impl IntoIterator<Item = String>,
) -> ExitCode {
    let request = Request::from(Command::parse_from(arguments));
    match toolchain.operate(&request) {
        Ok(report) if report.succeeded() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        // clap reports the error, as it reports its own: with the usage of the verb.
        Err(error) => {
            let mut line = Command::command();
            let message = error.to_string();
            let error = match line.find_subcommand_mut(request.verb.name()) {
                Some(verb) => verb.error(ErrorKind::ValueValidation, message),
                None => line.error(ErrorKind::ValueValidation, message),
            };
            let _ = error.print();
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Command;
    use clap::CommandFactory as _;

    /// The checks of clap on the definition of the command line: <https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html#testing>
    #[test]
    fn the_command_line_is_well_formed() {
        Command::command().debug_assert();
    }
}
