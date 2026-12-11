//! The binary, run the way it is used, on the content of the repository.
//! The content follows every rule of the document,
//! and holds what its recorded inventory holds: nothing lost, nothing unrecorded.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The inventory of `content/` as the last reviewed change left it.
/// After a change of the content, `cargo run --bin stoicheia -- inventory > <this file>`
/// records it again, and the diff of this file shows what the change lost.
const RECORDED_INVENTORY: &str = "tests/content/recorded.inventory";

/// The root of the repository, which the binary runs from.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Cargo builds the binary for the integration tests of its package:
/// <https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates>
fn stoicheia(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_stoicheia"))
        .args(arguments)
        .current_dir(root())
        .output()
        .expect("the binary runs")
}

fn report(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn the_content_follows_every_rule_of_the_document() {
    let output = stoicheia(&["inspect"]);
    assert!(output.status.success(), "{}", report(&output));
}

#[test]
fn the_content_holds_what_its_inventory_records() {
    let recorded = Path::new(env!("CARGO_MANIFEST_DIR")).join(RECORDED_INVENTORY);
    let output = stoicheia(&["compare", &recorded.display().to_string()]);
    assert!(
        output.status.success(),
        "{}\nIf every loss is wanted, record the inventory again:\n\
         cargo run --bin stoicheia -- inventory > source/configurators/command-line/{RECORDED_INVENTORY}",
        report(&output)
    );
}

/// The measures of the chapter of the audit that no edition of this program gives yet:
/// the edition stops and names each one, until that chapter describes the checks of this program.
const MEASURES_NOT_COMPUTED: usize = 16;

#[test]
fn the_markdown_edition_names_each_measure_that_it_cannot_give() {
    let output = stoicheia(&["produce"]);
    let errors = String::from_utf8_lossy(&output.stderr);
    let reasons: Vec<&str> = errors.lines().collect();
    assert_eq!(output.status.code(), Some(1), "{}", report(&output));
    assert!(output.stdout.is_empty(), "nothing is written");
    assert_eq!(reasons.len(), MEASURES_NOT_COMPUTED, "{errors}");
    assert!(
        reasons
            .iter()
            .all(|reason| reason.starts_with("error: the measure `")),
        "{errors}"
    );
}
