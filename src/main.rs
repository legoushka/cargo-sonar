mod sonar;
use sonar::{Issue, Issues};

use std::{
    convert::TryFrom,
    io::{BufRead as _, BufReader},
    process::{Command, Stdio},
};

use cargo_metadata::Message;

fn main() {
    let child = Command::new("cargo")
        .arg("clippy")
        .arg("--message-format=json")
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to execute 'cargo clippy'");
    let issues: Issues = child
        .stdout
        .into_iter()
        .flat_map(|stdout| BufReader::new(stdout).lines())
        .flatten()
        .flat_map(|line| serde_json::from_str::<Message>(&line))
        .flat_map(Issue::try_from)
        .collect();
    let file = std::fs::File::create("sonar.json").unwrap();
    println!("writing {} issues", issues.len());
    serde_json::to_writer_pretty(file, &issues).unwrap();
}
