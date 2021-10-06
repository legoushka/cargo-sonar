mod sonar;
use sonar::{Issue, Issues};

use std::{convert::TryFrom, io::BufRead as _};

use cargo_metadata::Message;

fn main() {
    let file = std::fs::File::open("clippy.json").unwrap();
    let file = std::io::BufReader::new(file);
    let issues: Issues = file
        .lines()
        .flatten()
        .flat_map(|line| serde_json::from_str::<Message>(&line))
        .flat_map(Issue::try_from)
        .collect();
    let file = std::fs::File::create("sonar.json").unwrap();
    serde_json::to_writer_pretty(file, &issues).unwrap();
}
