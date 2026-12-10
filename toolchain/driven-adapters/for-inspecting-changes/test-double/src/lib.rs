//! A repository whose state the test chooses.

use toolchain_driven_port_for_inspecting_changes::ForInspectingChanges;

/// Holds uncommitted changes, or not, as constructed.
#[derive(Clone, Copy, Debug)]
pub struct FixedChanges {
    pub uncommitted: bool,
}

impl ForInspectingChanges for FixedChanges {
    fn has_uncommitted_changes(&self) -> bool {
        self.uncommitted
    }
}
