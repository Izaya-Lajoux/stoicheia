//! The toolchain: turns an operation into jobs, one for each combination of its axes,
//! runs all of them, and reports each one.

mod catalog;

use catalog::{ARTIFACTS, CHECKS, Subject};
use toolchain_driven_port_for_executing_jobs::{self as executing, ForExecutingJobs, Job};
use toolchain_driven_port_for_inspecting_changes::ForInspectingChanges;
use toolchain_driven_port_for_reporting_progress::{
    Finished, ForReportingProgress, Operation, Results,
};
use toolchain_driving_port_for_operating_repository::{
    Baseline, ForOperatingRepository, JobReport, Profile, Report, Request, UsageError, Verb,
};

/// A Cargo target, binary or benchmark, and the package that declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CargoTarget {
    pub name: String,
    pub package: String,
}

/// What the repository declares, as the toolchain needs it to accept names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    /// Target tuples that the binaries ship to.
    pub targets: Vec<String>,
    /// The target tuple of the machine that runs the toolchain.
    pub host_target: String,
    /// Packages of the workspace.
    pub packages: Vec<String>,
    /// Binaries of the product: what `run` runs.
    pub binaries: Vec<CargoTarget>,
    pub benchmarks: Vec<CargoTarget>,
    /// Hosts that the repository declares.
    pub hosts: Vec<String>,
}

/// Applies verbs to the repository, through an executor of jobs, and reports each job.
pub struct Toolchain<Executor, Changes, Reporter> {
    executor: Executor,
    changes: Changes,
    reporter: Reporter,
    repository: Repository,
}

impl<Executor, Changes, Reporter> Toolchain<Executor, Changes, Reporter> {
    pub fn new(
        executor: Executor,
        changes: Changes,
        reporter: Reporter,
        repository: Repository,
    ) -> Self {
        Self {
            executor,
            changes,
            reporter,
            repository,
        }
    }
}

impl<Executor, Changes, Reporter> Toolchain<Executor, Changes, Reporter>
where
    Executor: ForExecutingJobs,
    Reporter: ForReportingProgress,
{
    /// Runs every job, even after a failure, and reports each one as it runs.
    fn run(&self, request: &Request, jobs: &[Job]) -> Report {
        let verb = request.verb;
        let results = match verb {
            Verb::Build => Results::Artifacts,
            Verb::Check | Verb::Fix => Results::Report,
            Verb::Run | Verb::Bench | Verb::Switch => Results::Program,
        };
        self.reporter.operation_started(Operation {
            verb: verb.name(),
            jobs: jobs.len(),
            results,
        });
        let report = Report {
            jobs: jobs
                .iter()
                .map(|job| {
                    let description = describe(job, request.profile);
                    self.reporter.job_started(&description);
                    let outcome = self.executor.execute(job);
                    self.reporter.job_finished(Finished {
                        description: &description,
                        succeeded: outcome.succeeded,
                        artifacts: &outcome.artifacts,
                        log: &outcome.log,
                    });
                    JobReport {
                        description,
                        succeeded: outcome.succeeded,
                    }
                })
                .collect(),
        };
        self.reporter.operation_finished();
        report
    }
}

impl<Executor, Changes, Reporter> ForOperatingRepository for Toolchain<Executor, Changes, Reporter>
where
    Executor: ForExecutingJobs,
    Changes: ForInspectingChanges,
    Reporter: ForReportingProgress,
{
    fn operate(&self, request: &Request) -> Result<Report, UsageError> {
        accept_options_of_verb(request)?;
        let repository = &self.repository;
        require_known("target", &request.targets, &repository.targets)?;
        require_known("package", &request.packages, &repository.packages)?;
        require_known("host", &request.hosts, &repository.hosts)?;
        let jobs = match request.verb {
            Verb::Build => {
                // The binaries by default: what `build` with no subject is for.
                let default = ["binaries".to_owned()];
                let names = if request.subjects.is_empty() {
                    &default[..]
                } else {
                    &request.subjects
                };
                let artifacts = select(ARTIFACTS, names)?;
                require_relevant_options(request, &artifacts)?;
                self.expand(
                    executing::Verb::Build,
                    &artifacts,
                    request,
                    Profile::Release,
                )
            }
            Verb::Check => {
                let checks = select(CHECKS, &request.subjects)?;
                require_relevant_options(request, &checks)?;
                self.expand(executing::Verb::Check, &checks, request, Profile::Dev)
            }
            Verb::Fix => {
                let fixes = select_fixes(&request.subjects)?;
                require_relevant_options(request, &fixes)?;
                if !request.allow_dirty && self.changes.has_uncommitted_changes() {
                    return Err(UsageError(
                        "the repository holds uncommitted changes: commit them, or pass --allow-dirty"
                            .to_owned(),
                    ));
                }
                let mut jobs = self.expand(executing::Verb::Fix, &fixes, request, Profile::Dev);
                jobs.extend(self.expand(executing::Verb::Check, &fixes, request, Profile::Dev));
                jobs
            }
            Verb::Run => vec![self.run_job(request)?],
            Verb::Bench => self.bench_jobs(request)?,
            Verb::Switch => vec![self.switch_job(request)?],
        };
        Ok(self.run(request, &jobs))
    }
}

impl<Executor, Changes, Reporter> Toolchain<Executor, Changes, Reporter> {
    /// One job for each combination of target, package and host that a subject splits along.
    fn expand(
        &self,
        verb: executing::Verb,
        subjects: &[Subject],
        request: &Request,
        default: Profile,
    ) -> Vec<Job> {
        let repository = &self.repository;
        let mut jobs = Vec::new();
        for subject in subjects {
            let packages = axis(subject.per_package, &request.packages, &[]);
            let hosts = axis(subject.per_host, &request.hosts, &repository.hosts);
            let profile = subject.profiled.then(|| request.profile.unwrap_or(default));
            let filter = request.filter.clone().filter(|_| subject.runs_cases);
            let targets = axis(subject.per_target, &request.targets, &repository.targets);
            for target in &targets {
                for package in &packages {
                    for host in &hosts {
                        jobs.push(Job {
                            verb,
                            subject: subject.name.to_owned(),
                            target: target.clone(),
                            package: package.clone(),
                            host: host.clone(),
                            profile: profile.map(job_profile),
                            filter: filter.clone(),
                            baseline: None,
                            arguments: Vec::new(),
                        });
                    }
                }
            }
        }
        jobs
    }

    fn run_job(&self, request: &Request) -> Result<Job, UsageError> {
        let repository = &self.repository;
        let name = single("binary", &request.subjects)?;
        let names: Vec<String> = repository
            .binaries
            .iter()
            .map(|binary| binary.name.clone())
            .collect();
        let Some(binary) = repository
            .binaries
            .iter()
            .find(|binary| binary.name == name)
        else {
            return Err(unknown("binary", name, &names));
        };
        let target = request.targets.first().unwrap_or(&repository.host_target);
        Ok(Job {
            verb: executing::Verb::Run,
            subject: binary.name.clone(),
            target: Some(target.clone()),
            package: Some(binary.package.clone()),
            host: None,
            profile: Some(job_profile(request.profile.unwrap_or(Profile::Dev))),
            filter: None,
            baseline: None,
            arguments: request.arguments.clone(),
        })
    }

    fn bench_jobs(&self, request: &Request) -> Result<Vec<Job>, UsageError> {
        let repository = &self.repository;
        let available: Vec<&CargoTarget> = repository
            .benchmarks
            .iter()
            .filter(|benchmark| {
                request.packages.is_empty() || request.packages.contains(&benchmark.package)
            })
            .collect();
        if available.is_empty() {
            let place = if request.packages.is_empty() {
                "the workspace"
            } else {
                "the packages chosen"
            };
            return Err(UsageError(format!("no benchmark in {place}")));
        }
        let names: Vec<String> = available
            .iter()
            .map(|benchmark| benchmark.name.clone())
            .collect();
        let chosen: Vec<&CargoTarget> = if request.subjects.is_empty() {
            available
        } else {
            distinct(&request.subjects)
                .iter()
                .map(|name| {
                    available
                        .iter()
                        .copied()
                        .find(|benchmark| benchmark.name == *name)
                        .ok_or_else(|| unknown("benchmark", name, &names))
                })
                .collect::<Result<_, _>>()?
        };
        let target = request.targets.first().unwrap_or(&repository.host_target);
        Ok(chosen
            .into_iter()
            .map(|benchmark| Job {
                verb: executing::Verb::Bench,
                subject: benchmark.name.clone(),
                target: Some(target.clone()),
                package: Some(benchmark.package.clone()),
                host: None,
                profile: None,
                filter: request.filter.clone(),
                baseline: request.baseline.clone().map(job_baseline),
                arguments: Vec::new(),
            })
            .collect())
    }

    fn switch_job(&self, request: &Request) -> Result<Job, UsageError> {
        let host = single("host", &request.subjects)?;
        require_known("host", &request.subjects, &self.repository.hosts)?;
        Ok(Job {
            verb: executing::Verb::Switch,
            subject: host.to_owned(),
            target: None,
            package: None,
            host: Some(host.to_owned()),
            profile: None,
            filter: None,
            baseline: None,
            arguments: Vec::new(),
        })
    }
}

/// The values of an axis: those given, or else the defaults; a single `None` when it does not apply.
/// A value given twice makes one job, not two.
fn axis(applies: bool, given: &[String], defaults: &[String]) -> Vec<Option<String>> {
    let values = if given.is_empty() { defaults } else { given };
    if applies && !values.is_empty() {
        distinct(values).into_iter().map(Some).collect()
    } else {
        vec![None]
    }
}

/// The values, each one once, in the order of their first occurrence.
fn distinct(values: &[String]) -> Vec<String> {
    let mut distinct: Vec<String> = Vec::new();
    for value in values {
        if !distinct.contains(value) {
            distinct.push(value.clone());
        }
    }
    distinct
}

/// The subjects that the names choose, in the order of the catalog; all of them for no name.
fn select(catalog: &[Subject], names: &[String]) -> Result<Vec<Subject>, UsageError> {
    if names.is_empty() {
        return Ok(catalog.to_vec());
    }
    let mut chosen: Vec<Subject> = Vec::new();
    for name in names {
        let named: Vec<Subject> = catalog
            .iter()
            .copied()
            .filter(|subject| subject.is_named(name))
            .collect();
        if named.is_empty() {
            return Err(unknown("subject", name, &names_of(catalog)));
        }
        for subject in named {
            if !chosen.contains(&subject) {
                chosen.push(subject);
            }
        }
    }
    Ok(chosen)
}

/// The checks that `fix` can correct: a group keeps its members with a fix,
/// and a member named directly must have one.
fn select_fixes(names: &[String]) -> Result<Vec<Subject>, UsageError> {
    let fixable: Vec<Subject> = CHECKS
        .iter()
        .copied()
        .filter(|subject| subject.fixable)
        .collect();
    for name in names {
        if let Some(subject) = CHECKS.iter().find(|subject| subject.name == *name)
            && !subject.fixable
        {
            return Err(UsageError(format!(
                "`{name}` has no fix; expected one of: {}",
                names_of(&fixable).join(", ")
            )));
        }
    }
    let fixes: Vec<Subject> = select(CHECKS, names)?
        .into_iter()
        .filter(|subject| subject.fixable)
        .collect();
    if fixes.is_empty() {
        return Err(UsageError(format!(
            "no subject chosen has a fix; expected one of: {}",
            names_of(&fixable).join(", ")
        )));
    }
    Ok(fixes)
}

/// The names that choose subjects of the catalog: each group, then its members.
fn names_of(catalog: &[Subject]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for subject in catalog {
        if let Some((group, _)) = subject.name.split_once('.')
            && !names.iter().any(|name| name == group)
        {
            names.push(group.to_owned());
        }
        names.push(subject.name.to_owned());
    }
    names
}

/// Refuses an option that the verb does not take.
fn accept_options_of_verb(request: &Request) -> Result<(), UsageError> {
    use Verb::{Bench, Build, Check, Fix, Run};
    let options: [(&str, bool, &[Verb]); 8] = [
        (
            "--target",
            !request.targets.is_empty(),
            &[Build, Run, Check, Fix, Bench],
        ),
        (
            "--package",
            !request.packages.is_empty(),
            &[Build, Check, Fix, Bench],
        ),
        ("--host", !request.hosts.is_empty(), &[Build, Check]),
        ("--profile", request.profile.is_some(), &[Build, Run, Check]),
        ("--filter", request.filter.is_some(), &[Check, Bench]),
        (
            "--save-baseline or --baseline",
            request.baseline.is_some(),
            &[Bench],
        ),
        ("--allow-dirty", request.allow_dirty, &[Fix]),
        ("arguments after --", !request.arguments.is_empty(), &[Run]),
    ];
    for (option, given, verbs) in options {
        if given && !verbs.contains(&request.verb) {
            return Err(UsageError(format!(
                "{option} does not apply to {}",
                request.verb.name()
            )));
        }
    }
    if matches!(request.verb, Run | Bench) && request.targets.len() > 1 {
        return Err(UsageError(format!(
            "{} takes one --target",
            request.verb.name()
        )));
    }
    Ok(())
}

/// Refuses an option that no chosen subject accepts.
fn require_relevant_options(request: &Request, subjects: &[Subject]) -> Result<(), UsageError> {
    type Accepts = fn(&Subject) -> bool;
    let options: [(&str, bool, Accepts); 5] = [
        ("--target", !request.targets.is_empty(), |subject| {
            subject.per_target
        }),
        ("--package", !request.packages.is_empty(), |subject| {
            subject.per_package
        }),
        ("--profile", request.profile.is_some(), |subject| {
            subject.profiled
        }),
        ("--filter", request.filter.is_some(), |subject| {
            subject.runs_cases
        }),
        ("--host", !request.hosts.is_empty(), |subject| {
            subject.per_host
        }),
    ];
    for (option, given, accepts) in options {
        if given && !subjects.iter().any(accepts) {
            return Err(UsageError(format!(
                "{option} applies to none of the subjects chosen"
            )));
        }
    }
    Ok(())
}

fn require_known(kind: &str, values: &[String], known: &[String]) -> Result<(), UsageError> {
    match values.iter().find(|value| !known.contains(value)) {
        Some(value) => Err(unknown(kind, value, known)),
        None => Ok(()),
    }
}

fn single<'request>(kind: &str, values: &'request [String]) -> Result<&'request str, UsageError> {
    match values {
        [value] => Ok(value),
        _ => Err(UsageError(format!("expected one {kind}"))),
    }
}

fn unknown(kind: &str, value: &str, known: &[String]) -> UsageError {
    UsageError(format!(
        "unknown {kind} `{value}`; expected one of: {}",
        known.join(", ")
    ))
}

/// The job as a command that runs it alone: the verb, the subject, and the options of the job
/// that the command line takes. The profile appears only when the request chose it.
fn describe(job: &Job, profile: Option<Profile>) -> String {
    use executing::Verb::{Bench, Build, Check, Fix, Run, Switch};
    let verb = match job.verb {
        Build => "build",
        Run => "run",
        Check => "check",
        Fix => "fix",
        Bench => "bench",
        Switch => "switch",
    };
    let mut words = vec![verb.to_owned(), job.subject.clone()];
    let mut option = |name: &str, value: Option<&str>| {
        if let Some(value) = value {
            words.extend([name.to_owned(), value.to_owned()]);
        }
    };
    option("--target", job.target.as_deref());
    // The binary of run names its package; the host of switch is its subject.
    option(
        "--package",
        job.package.as_deref().filter(|_| job.verb != Run),
    );
    option("--host", job.host.as_deref().filter(|_| job.verb != Switch));
    option(
        "--profile",
        profile.filter(|_| job.profile.is_some()).map(profile_name),
    );
    option("--filter", job.filter.as_deref());
    match &job.baseline {
        Some(executing::Baseline::Save(name)) => option("--save-baseline", Some(name)),
        Some(executing::Baseline::Compare(name)) => option("--baseline", Some(name)),
        None => {}
    }
    if !job.arguments.is_empty() {
        words.push("--".to_owned());
        words.extend(job.arguments.iter().cloned());
    }
    words
        .iter()
        .map(|word| quoted(word))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A word as a POSIX shell reads it back: quoted when it holds a character that the shell treats
/// apart: <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02>
fn quoted(word: &str) -> String {
    let plain =
        |character: char| character.is_ascii_alphanumeric() || "-_./:=+,@".contains(character);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

const fn profile_name(profile: Profile) -> &'static str {
    match profile {
        Profile::Dev => "dev",
        Profile::Release => "release",
    }
}

fn job_profile(profile: Profile) -> executing::Profile {
    match profile {
        Profile::Dev => executing::Profile::Dev,
        Profile::Release => executing::Profile::Release,
    }
}

fn job_baseline(baseline: Baseline) -> executing::Baseline {
    match baseline {
        Baseline::Save(name) => executing::Baseline::Save(name),
        Baseline::Compare(name) => executing::Baseline::Compare(name),
    }
}
