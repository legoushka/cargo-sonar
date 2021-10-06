mod sonar;
use sonar::{Issue, Issues};

use std::{
    convert::TryFrom,
    io::{BufRead as _, BufReader},
    process::{Command, Stdio},
};

fn main() {
    println!("running clippy");
    let clippy_cmd = Command::new("cargo")
        .arg("clippy")
        .arg("--message-format=json")
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to execute 'cargo clippy'");
    let clippy_issues: Issues = clippy_cmd
        .stdout
        .into_iter()
        .flat_map(|stdout| BufReader::new(stdout).lines())
        .flatten()
        .flat_map(|line| serde_json::from_str::<cargo_metadata::Message>(&line))
        .flat_map(Issue::try_from)
        .collect();
    println!("running audit");
    let audit_cmd = Command::new("cargo")
        .arg("audit")
        .arg("--json")
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to execute 'cargo audit'");
    let audit_issues: Issues = audit_cmd
        .stdout
        .map(|stdout| {
            serde_json::from_reader::<_, rustsec::report::Report>(stdout)
                .expect("failed to be parsed as a 'rustsec::report::Report'")
        })
        .map(Issues::from)
        .unwrap_or_default();
    let mut issues = clippy_issues;
    issues.extend(audit_issues);
    let file = std::fs::File::create("sonar.json").unwrap();
    println!("writing {} issues", issues.len());
    serde_json::to_writer_pretty(file, &issues).unwrap();
}
