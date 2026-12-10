//! What the toolchain requires before it changes files: whether the repository holds changes.

/// Inspects the changes of the repository.
pub trait ForInspectingChanges {
    /// Whether the repository holds changes that no commit records, untracked files included.
    fn has_uncommitted_changes(&self) -> bool;
}
