//! Executes nothing: records each job, and fails those of the subjects that it is told to fail.

use std::cell::RefCell;
use toolchain_driven_port_for_executing_jobs::{ForExecutingJobs, Job, Outcome};

#[derive(Debug, Default)]
pub struct RecordingExecutor {
    failing_subjects: Vec<String>,
    executed: RefCell<Vec<Job>>,
}

impl RecordingExecutor {
    /// An executor whose jobs fail for these subjects, and succeed for the others.
    pub fn failing(subjects: &[&str]) -> Self {
        Self {
            failing_subjects: subjects.iter().map(|&subject| subject.to_owned()).collect(),
            executed: RefCell::default(),
        }
    }

    /// The jobs executed so far, in order.
    pub fn executed(&self) -> Vec<Job> {
        self.executed.borrow().clone()
    }
}

impl ForExecutingJobs for &RecordingExecutor {
    fn execute(&self, job: &Job) -> Outcome {
        self.executed.borrow_mut().push(job.clone());
        let succeeded = !self.failing_subjects.contains(&job.subject);
        Outcome {
            succeeded,
            artifacts: Vec::new(),
            log: if succeeded {
                String::new()
            } else {
                format!("{} failed", job.subject)
            },
        }
    }
}
