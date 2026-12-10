//! The subjects that the verbs act on, and the options that each one accepts.
//! A name has the form `group.member`, and naming a group chooses all of its members.

/// A subject, and the axes along which it splits into jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is one independent axis of the API"
)]
pub struct Subject {
    pub name: &'static str,
    /// `fix` can correct it.
    pub fixable: bool,
    /// One job for each target: it depends on the target.
    pub per_target: bool,
    /// It concerns Rust code, so `--package` narrows it.
    pub per_package: bool,
    /// It compiles Rust code, so `--profile` applies.
    pub profiled: bool,
    /// It runs cases, so `--filter` applies.
    pub runs_cases: bool,
    /// One job for each host.
    pub per_host: bool,
}

const fn subject(name: &'static str) -> Subject {
    Subject {
        name,
        fixable: false,
        per_target: false,
        per_package: false,
        profiled: false,
        runs_cases: false,
        per_host: false,
    }
}

impl Subject {
    const fn fixable(self) -> Self {
        Self {
            fixable: true,
            ..self
        }
    }

    const fn per_target(self) -> Self {
        Self {
            per_target: true,
            ..self
        }
    }

    /// Rust code: `--package` narrows it.
    const fn per_package(self) -> Self {
        Self {
            per_package: true,
            ..self
        }
    }

    /// Rust code that compiles: `--package` and `--profile` apply.
    const fn compiled(self) -> Self {
        Self {
            profiled: true,
            ..self.per_package()
        }
    }

    const fn runs_cases(self) -> Self {
        Self {
            runs_cases: true,
            ..self
        }
    }

    const fn per_host(self) -> Self {
        Self {
            per_host: true,
            ..self
        }
    }

    /// Whether the name chooses this subject: its own name, or the name of its group.
    pub fn is_named(&self, name: &str) -> bool {
        self.name == name
            || self
                .name
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with('.'))
    }
}

/// What `check` and `fix` act on.
pub const CHECKS: &[Subject] = &[
    // Fixes nothing: it fails on a file that breaks a rule of .editorconfig.
    subject("format.editorconfig"),
    subject("format.line-endings").fixable(),
    subject("format.markdown").fixable(),
    subject("format.nix").fixable(),
    subject("format.rust").fixable(),
    subject("format.toml").fixable(),
    subject("lints.rust").fixable().per_target().compiled(),
    subject("lints.documentation").per_target().per_package(),
    subject("lints.nix").fixable(),
    subject("lints.shell"),
    subject("lints.spelling").fixable(),
    subject("lints.workflows").fixable(),
    subject("dependencies.advisories"),
    subject("dependencies.bans"),
    subject("dependencies.licenses"),
    subject("dependencies.sources"),
    subject("dependencies.unused").fixable(),
    subject("documents.links"),
    subject("tests.unit").per_target().compiled().runs_cases(),
    subject("tests.integration")
        .per_target()
        .compiled()
        .runs_cases(),
    subject("tests.documentation")
        .per_target()
        .compiled()
        .runs_cases(),
    // The system of each host builds.
    subject("tests.hosts").per_host(),
];

/// What `build` produces.
pub const ARTIFACTS: &[Subject] = &[
    subject("binaries").per_target().compiled(),
    subject("documentation").per_package(),
    subject("hosts").per_host(),
    subject("licenses"),
];
