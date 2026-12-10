//! What the toolchain requires to show its work: something that reports each job as it runs.

/// Where the result of an operation goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Results {
    /// The report of the jobs: the result of check and fix.
    Report,
    /// The paths of the artifacts: the result of build.
    Artifacts,
    /// What the program prints to the terminal itself: the result of run, bench and switch.
    Program,
}

/// An operation, before its first job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operation<'operation> {
    /// The verb, as the command line names it.
    pub verb: &'operation str,
    pub jobs: usize,
    pub results: Results,
}

/// A job, once it ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finished<'job> {
    /// The verb and the subject of the job, with the options that split it off.
    pub description: &'job str,
    pub succeeded: bool,
    pub artifacts: &'job [String],
    /// What the tools printed, color sequences included: worth showing when the job failed.
    pub log: &'job str,
}

/// Reports the jobs of an operation, in the order they run.
pub trait ForReportingProgress {
    fn operation_started(&self, operation: Operation<'_>);
    fn job_started(&self, description: &str);
    fn job_finished(&self, job: Finished<'_>);
    fn operation_finished(&self);
}
