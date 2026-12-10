//! The changes of the repository, as `git status` reports them.

use std::process::Command;
use toolchain_driven_port_for_inspecting_changes::ForInspectingChanges;

/// The repository that contains the working directory.
#[derive(Clone, Copy, Debug, Default)]
pub struct Git;

impl ForInspectingChanges for Git {
    /// A repository that Git cannot read counts as one with changes, so that nothing overwrites it.
    fn has_uncommitted_changes(&self) -> bool {
        // --porcelain prints one line for each changed or untracked file, and nothing otherwise:
        // https://git-scm.com/docs/git-status#_porcelain_format_version_1
        Command::new("git")
            .args(["status", "--porcelain"])
            .output()
            .map_or(true, |output| {
                !output.status.success() || !output.stdout.is_empty()
            })
    }
}
