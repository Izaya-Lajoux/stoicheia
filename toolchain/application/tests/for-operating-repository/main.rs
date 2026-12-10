//! The toolchain, through its driving port, with test doubles for what it requires.

use toolchain_application::{CargoTarget, Repository, Toolchain};
use toolchain_driven_adapter_for_executing_jobs_test_double::RecordingExecutor;
use toolchain_driven_adapter_for_inspecting_changes_test_double::FixedChanges;
use toolchain_driven_adapter_for_reporting_progress_test_double::RecordingReporter;
use toolchain_driven_port_for_executing_jobs::{Job, Profile as JobProfile, Verb as JobVerb};
use toolchain_driving_port_for_operating_repository::{
    ForOperatingRepository, Profile, Report, Request, UsageError, Verb,
};

const LINUX: &str = "x86_64-unknown-linux-gnu";
const WINDOWS: &str = "x86_64-pc-windows-gnu";

fn repository(benchmarks: Vec<CargoTarget>) -> Repository {
    Repository {
        targets: vec![LINUX.to_owned(), WINDOWS.to_owned()],
        host_target: LINUX.to_owned(),
        packages: vec!["engine".to_owned(), "game".to_owned()],
        binaries: vec![CargoTarget {
            name: "game".to_owned(),
            package: "game".to_owned(),
        }],
        benchmarks,
        hosts: vec!["workstation".to_owned()],
    }
}

/// Operates on a repository with no benchmark, whose changes are all committed.
fn operate(request: &Request, executor: &RecordingExecutor) -> Result<Report, UsageError> {
    let reporter = RecordingReporter::default();
    let toolchain = Toolchain::new(
        executor,
        FixedChanges { uncommitted: false },
        &reporter,
        repository(Vec::new()),
    );
    toolchain.operate(request)
}

fn request(verb: Verb, subjects: &[&str]) -> Request {
    Request {
        subjects: subjects.iter().map(|&subject| subject.to_owned()).collect(),
        ..Request::new(verb)
    }
}

fn subjects_and_targets(jobs: &[Job]) -> Vec<(String, Option<String>)> {
    jobs.iter()
        .map(|job| (job.subject.clone(), job.target.clone()))
        .collect()
}

fn pair(subject: &str, target: Option<&str>) -> (String, Option<String>) {
    (subject.to_owned(), target.map(str::to_owned))
}

#[test]
fn a_group_chooses_its_members_once_for_each_target_that_they_depend_on() {
    let executor = RecordingExecutor::default();
    operate(&request(Verb::Check, &["lints"]), &executor).unwrap();
    assert_eq!(
        subjects_and_targets(&executor.executed()),
        [
            pair("lints.rust", Some(LINUX)),
            pair("lints.rust", Some(WINDOWS)),
            pair("lints.documentation", Some(LINUX)),
            pair("lints.documentation", Some(WINDOWS)),
            pair("lints.nix", None),
            pair("lints.shell", None),
            pair("lints.spelling", None),
            pair("lints.workflows", None),
        ]
    );
}

#[test]
fn check_with_no_subject_runs_every_check() {
    let executor = RecordingExecutor::default();
    operate(&Request::new(Verb::Check), &executor).unwrap();
    let jobs = executor.executed();
    assert_eq!(jobs.len(), 27);
    assert!(
        jobs.iter()
            .any(|job| job.subject == "tests.hosts" && job.host.as_deref() == Some("workstation"))
    );
    assert!(jobs.iter().all(|job| job.verb == JobVerb::Check));
}

#[test]
fn a_package_and_a_filter_reach_the_job_in_the_default_profile_of_check() {
    let executor = RecordingExecutor::default();
    let request = Request {
        packages: vec!["engine".to_owned()],
        filter: Some("orbit".to_owned()),
        targets: vec![WINDOWS.to_owned()],
        ..request(Verb::Check, &["tests.unit"])
    };
    operate(&request, &executor).unwrap();
    let [job] = executor.executed().try_into().unwrap();
    assert_eq!(job.target.as_deref(), Some(WINDOWS));
    assert_eq!(job.package.as_deref(), Some("engine"));
    assert_eq!(job.filter.as_deref(), Some("orbit"));
    assert_eq!(job.profile, Some(JobProfile::Dev));
}

#[test]
fn run_takes_the_machine_itself_by_default() {
    let executor = RecordingExecutor::default();
    operate(&request(Verb::Run, &["game"]), &executor).unwrap();
    let [job] = executor.executed().try_into().unwrap();
    assert_eq!(job.target.as_deref(), Some(LINUX));
    assert_eq!(job.package.as_deref(), Some("game"));
}

#[test]
fn a_target_narrows_the_subjects_that_depend_on_it() {
    let executor = RecordingExecutor::default();
    let request = Request {
        targets: vec![WINDOWS.to_owned()],
        ..request(Verb::Check, &["lints.rust", "tests"])
    };
    operate(&request, &executor).unwrap();
    assert_eq!(
        subjects_and_targets(&executor.executed()),
        [
            pair("lints.rust", Some(WINDOWS)),
            pair("tests.unit", Some(WINDOWS)),
            pair("tests.integration", Some(WINDOWS)),
            pair("tests.documentation", Some(WINDOWS)),
            pair("tests.hosts", None),
        ]
    );
}

#[test]
fn check_runs_every_job_and_reports_each_failure() {
    let executor = RecordingExecutor::failing(&["format.nix", "format.toml"]);
    let report = operate(&request(Verb::Check, &["format"]), &executor).unwrap();
    assert!(!report.succeeded());
    assert_eq!(report.jobs.len(), 6);
    let failed: Vec<&str> = report
        .jobs
        .iter()
        .filter(|job| !job.succeeded)
        .map(|job| job.description.as_str())
        .collect();
    assert_eq!(failed, ["check format.nix", "check format.toml"]);
}

#[test]
fn an_option_that_no_chosen_subject_accepts_is_an_error() {
    let executor = RecordingExecutor::default();
    let request = Request {
        filter: Some("x".to_owned()),
        ..request(Verb::Check, &["format"])
    };
    let error = operate(&request, &executor).unwrap_err();
    assert_eq!(error.0, "--filter applies to none of the subjects chosen");
    assert!(executor.executed().is_empty());
}

#[test]
fn an_option_of_another_verb_is_an_error() {
    let executor = RecordingExecutor::default();
    let request = Request {
        allow_dirty: true,
        ..Request::new(Verb::Check)
    };
    assert_eq!(
        operate(&request, &executor).unwrap_err().0,
        "--allow-dirty does not apply to check"
    );
}

#[test]
fn an_unknown_subject_is_an_error_that_lists_the_names() {
    let executor = RecordingExecutor::default();
    let error = operate(&request(Verb::Check, &["lint"]), &executor).unwrap_err();
    assert!(
        error
            .0
            .starts_with("unknown subject `lint`; expected one of: format, format.editorconfig,")
    );
}

#[test]
fn an_unknown_value_is_an_error() {
    let executor = RecordingExecutor::default();
    let request = Request {
        packages: vec!["nope".to_owned()],
        ..request(Verb::Check, &["tests"])
    };
    assert_eq!(
        operate(&request, &executor).unwrap_err().0,
        "unknown package `nope`; expected one of: engine, game"
    );
}

#[test]
fn fix_keeps_the_members_of_a_group_that_have_a_fix_then_checks_them_again() {
    let executor = RecordingExecutor::default();
    let request = Request {
        targets: vec![LINUX.to_owned()],
        ..request(Verb::Fix, &["lints"])
    };
    operate(&request, &executor).unwrap();
    let executed: Vec<(JobVerb, String)> = executor
        .executed()
        .into_iter()
        .map(|job| (job.verb, job.subject))
        .collect();
    let fix = |subject: &str| (JobVerb::Fix, subject.to_owned());
    let check = |subject: &str| (JobVerb::Check, subject.to_owned());
    assert_eq!(
        executed,
        [
            fix("lints.rust"),
            fix("lints.nix"),
            fix("lints.spelling"),
            fix("lints.workflows"),
            check("lints.rust"),
            check("lints.nix"),
            check("lints.spelling"),
            check("lints.workflows"),
        ]
    );
}

#[test]
fn fix_of_a_member_with_no_fix_is_an_error_that_lists_those_with_one() {
    let executor = RecordingExecutor::default();
    let error = operate(&request(Verb::Fix, &["lints.shell"]), &executor).unwrap_err();
    assert!(
        error
            .0
            .starts_with("`lints.shell` has no fix; expected one of: format, format.line-endings,")
    );
}

#[test]
fn fix_refuses_uncommitted_changes_unless_allowed() {
    let executor = RecordingExecutor::default();
    let reporter = RecordingReporter::default();
    let dirty = Toolchain::new(
        &executor,
        FixedChanges { uncommitted: true },
        &reporter,
        repository(Vec::new()),
    );
    let refused = dirty.operate(&request(Verb::Fix, &["format"])).unwrap_err();
    assert!(refused.0.contains("--allow-dirty"));
    assert!(executor.executed().is_empty());
    let allowed = Request {
        allow_dirty: true,
        ..request(Verb::Fix, &["format"])
    };
    assert!(dirty.operate(&allowed).unwrap().succeeded());
}

#[test]
fn build_produces_the_binaries_for_every_target_in_release_by_default() {
    let executor = RecordingExecutor::default();
    operate(&Request::new(Verb::Build), &executor).unwrap();
    let jobs = executor.executed();
    assert_eq!(
        subjects_and_targets(&jobs),
        [
            pair("binaries", Some(LINUX)),
            pair("binaries", Some(WINDOWS))
        ]
    );
    assert!(
        jobs.iter()
            .all(|job| job.profile == Some(JobProfile::Release))
    );
}

#[test]
fn build_takes_the_profile_that_it_is_given() {
    let executor = RecordingExecutor::default();
    let request = Request {
        profile: Some(Profile::Dev),
        ..request(Verb::Build, &["binaries"])
    };
    operate(&request, &executor).unwrap();
    assert!(
        executor
            .executed()
            .iter()
            .all(|job| job.profile == Some(JobProfile::Dev))
    );
}

#[test]
fn run_of_an_unknown_binary_is_an_error() {
    let executor = RecordingExecutor::default();
    assert_eq!(
        operate(&request(Verb::Run, &["nope"]), &executor)
            .unwrap_err()
            .0,
        "unknown binary `nope`; expected one of: game"
    );
}

#[test]
fn bench_measures_every_benchmark_of_the_packages_chosen() {
    let executor = RecordingExecutor::default();
    let benchmarks = vec![
        CargoTarget {
            name: "orbits".to_owned(),
            package: "engine".to_owned(),
        },
        CargoTarget {
            name: "frames".to_owned(),
            package: "game".to_owned(),
        },
    ];
    let reporter = RecordingReporter::default();
    let toolchain = Toolchain::new(
        &executor,
        FixedChanges { uncommitted: false },
        &reporter,
        repository(benchmarks),
    );
    let request = Request {
        packages: vec!["engine".to_owned()],
        ..Request::new(Verb::Bench)
    };
    toolchain.operate(&request).unwrap();
    assert_eq!(
        subjects_and_targets(&executor.executed()),
        [pair("orbits", Some(LINUX))]
    );
}

#[test]
fn bench_with_no_benchmark_is_an_error() {
    let executor = RecordingExecutor::default();
    assert_eq!(
        operate(&Request::new(Verb::Bench), &executor)
            .unwrap_err()
            .0,
        "no benchmark in the workspace"
    );
}

#[test]
fn switch_activates_a_declared_host_only() {
    let executor = RecordingExecutor::default();
    operate(&request(Verb::Switch, &["workstation"]), &executor).unwrap();
    assert_eq!(executor.executed()[0].host.as_deref(), Some("workstation"));
    assert_eq!(
        operate(&request(Verb::Switch, &["laptop"]), &executor)
            .unwrap_err()
            .0,
        "unknown host `laptop`; expected one of: workstation"
    );
}

#[test]
fn each_job_is_reported_as_it_runs_and_check_reports_its_results() {
    let executor = RecordingExecutor::failing(&["format.nix"]);
    let reporter = RecordingReporter::default();
    let toolchain = Toolchain::new(
        &executor,
        FixedChanges { uncommitted: false },
        &reporter,
        repository(Vec::new()),
    );
    toolchain
        .operate(&request(Verb::Check, &["format.nix", "format.rust"]))
        .unwrap();
    assert_eq!(
        reporter.events(),
        [
            "started check 2 Report",
            "running check format.nix",
            "failed check format.nix",
            "running check format.rust",
            "ok check format.rust",
            "finished",
        ]
    );
}

#[test]
fn a_value_given_twice_makes_one_job() {
    let executor = RecordingExecutor::default();
    let request = Request {
        targets: vec![LINUX.to_owned(), LINUX.to_owned()],
        ..request(Verb::Check, &["lints.documentation"])
    };
    operate(&request, &executor).unwrap();
    assert_eq!(executor.executed().len(), 1);
}

#[test]
fn each_job_is_described_as_a_command_that_runs_it_alone() {
    let describe = |request: Request| {
        let report = operate(&request, &RecordingExecutor::default()).unwrap();
        report
            .jobs
            .into_iter()
            .map(|job| job.description)
            .collect::<Vec<_>>()
    };
    let run = Request {
        profile: Some(Profile::Release),
        arguments: vec!["--seed".to_owned(), "a b".to_owned()],
        ..request(Verb::Run, &["game"])
    };
    assert_eq!(
        describe(run),
        [format!(
            "run game --target {LINUX} --profile release -- --seed 'a b'"
        )]
    );
    let check = Request {
        packages: vec!["engine".to_owned()],
        filter: Some("orbit".to_owned()),
        targets: vec![WINDOWS.to_owned()],
        ..request(Verb::Check, &["tests.unit"])
    };
    assert_eq!(
        describe(check),
        [format!(
            "check tests.unit --target {WINDOWS} --package engine --filter orbit"
        )]
    );
}
