//! Reports nothing: records each event, as a line.

use std::cell::RefCell;
use toolchain_driven_port_for_reporting_progress::{Finished, ForReportingProgress, Operation};

#[derive(Debug, Default)]
pub struct RecordingReporter {
    events: RefCell<Vec<String>>,
}

impl RecordingReporter {
    /// The events reported so far, in order.
    pub fn events(&self) -> Vec<String> {
        self.events.borrow().clone()
    }

    fn record(&self, event: String) {
        self.events.borrow_mut().push(event);
    }
}

impl ForReportingProgress for &RecordingReporter {
    fn operation_started(&self, operation: Operation<'_>) {
        self.record(format!(
            "started {} {} {:?}",
            operation.verb, operation.jobs, operation.results
        ));
    }

    fn job_started(&self, description: &str) {
        self.record(format!("running {description}"));
    }

    fn job_finished(&self, job: Finished<'_>) {
        let status = if job.succeeded { "ok" } else { "failed" };
        self.record(format!("{status} {}", job.description));
    }

    fn operation_finished(&self) {
        self.record("finished".to_owned());
    }
}
