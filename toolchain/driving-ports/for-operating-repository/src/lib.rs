//! What the toolchain provides: a verb, applied to subjects of the repository along options.

use std::fmt;

/// What an operation does to its subjects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    /// Produces artifacts.
    Build,
    /// Builds a binary and runs it.
    Run,
    /// Tells whether the subjects are right.
    Check,
    /// Corrects the subjects, then checks them again.
    Fix,
    /// Measures benchmarks.
    Bench,
    /// Builds a host and activates it.
    Switch,
}

impl Verb {
    /// The name of the verb: the command that runs it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Run => "run",
            Self::Check => "check",
            Self::Fix => "fix",
            Self::Bench => "bench",
            Self::Switch => "switch",
        }
    }
}

/// A profile of Cargo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Dev,
    Release,
}

/// What a benchmark does with a baseline: saves its measures under a name, or compares with them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Baseline {
    Save(String),
    Compare(String),
}

/// One operation, as the user asks for it. An empty list leaves the choice to the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub verb: Verb,
    /// Artifacts, checks, benchmarks, a binary or a host, as the verb expects.
    pub subjects: Vec<String>,
    /// Target tuples, such as `x86_64-pc-windows-gnu`.
    pub targets: Vec<String>,
    /// Packages of the workspace.
    pub packages: Vec<String>,
    /// Hosts that the repository declares.
    pub hosts: Vec<String>,
    pub profile: Option<Profile>,
    /// A pattern that the names of the cases to run contain.
    pub filter: Option<String>,
    pub baseline: Option<Baseline>,
    /// Lets `fix` change a repository that holds uncommitted changes.
    pub allow_dirty: bool,
    /// What `run` passes on to the binary.
    pub arguments: Vec<String>,
}

impl Request {
    /// A request for the verb alone: every choice left to its default.
    pub fn new(verb: Verb) -> Self {
        Self {
            verb,
            subjects: Vec::new(),
            targets: Vec::new(),
            packages: Vec::new(),
            hosts: Vec::new(),
            profile: None,
            filter: None,
            baseline: None,
            allow_dirty: false,
            arguments: Vec::new(),
        }
    }
}

/// The result of one job: what it covered, and whether it succeeded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobReport {
    pub description: String,
    pub succeeded: bool,
}

/// The results of the jobs of an operation, in the order they ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub jobs: Vec<JobReport>,
}

impl Report {
    pub fn succeeded(&self) -> bool {
        self.jobs.iter().all(|job| job.succeeded)
    }
}

/// A request that the toolchain refuses before it runs anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

impl fmt::Display for UsageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for UsageError {}

/// Applies a verb to subjects of the repository.
pub trait ForOperatingRepository {
    /// Runs every job of the request, even after a failure, and reports each of them.
    ///
    /// # Errors
    ///
    /// A [`UsageError`] when the request names an unknown subject or value,
    /// or an option that no chosen subject accepts.
    fn operate(&self, request: &Request) -> Result<Report, UsageError>;
}
