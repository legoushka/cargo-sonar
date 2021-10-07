use std::{
    convert::TryFrom,
    io::{BufRead, BufReader},
    process::{Command, Stdio},
};

use crate::sonar::{Issue, Issues};

pub struct Clippy;

impl std::convert::TryInto<Issues> for Clippy {
    type Error = std::io::Error;

    fn try_into(self) -> Result<Issues, Self::Error> {
        let clippy_cmd = Command::new("cargo")
            .arg("clippy")
            .arg("--message-format=json")
            .stdout(Stdio::piped())
            .spawn()?;
        let issues = clippy_cmd
            .stdout
            .into_iter()
            .flat_map(|stdout| BufReader::new(stdout).lines())
            .flatten()
            .flat_map(|line| serde_json::from_str::<cargo_metadata::Message>(&line))
            .flat_map(Issue::try_from)
            .collect();
        Ok(issues)
    }
}
