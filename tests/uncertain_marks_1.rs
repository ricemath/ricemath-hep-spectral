//! Marks of the functions of the task UNCERTAIN-REST-1 carry no `to do` in the column `reason`.
#![cfg(test)]

use std::path::PathBuf;

#[test]
fn no_function_of_the_task_says_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    let names = [
        ("energy_loss", "langaus_mode"),
        ("event_shapes/mod", "event_isotropy"),
        ("pileup", "compound_poisson_panjer"),
        ("pulse", "optimal_filter"),
        ("transverse", "transverse_momentum"),
    ];
    for (module, name) in names {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name} has no line"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(!reason.contains("to do"), "{module}::{name} says to do");
    }
}
