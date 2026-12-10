//! What the toolchain requires to act: something that executes one job.

/// What a job does to its subject, as the verb of the operation names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Build,
    Run,
    Check,
    Fix,
    Bench,
    Switch,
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

/// One subject, for at most one target, package and host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub verb: Verb,
    /// A check, an artifact, a benchmark, a binary or a host, named as the catalog names it.
    pub subject: String,
    pub target: Option<String>,
    pub package: Option<String>,
    pub host: Option<String>,
    pub profile: Option<Profile>,
    pub filter: Option<String>,
    pub baseline: Option<Baseline>,
    pub arguments: Vec<String>,
}

/// What a job produced.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub succeeded: bool,
    /// The paths of the artifacts that a build produced.
    pub artifacts: Vec<String>,
    /// What the tools printed, in order, color sequences included; empty for a program that
    /// printed to the terminal itself.
    pub log: String,
}

/// Executes jobs.
pub trait ForExecutingJobs {
    /// Executes the job, and tells what it produced.
    fn execute(&self, job: &Job) -> Outcome;
}
