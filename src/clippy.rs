use crate::sonar::{Issue, Issues};
use std::{
    convert::TryFrom,
    io::{BufRead, BufReader},
    process::{Command, Stdio},
};
use tracing::{debug, info, trace};

#[derive(Debug)]
pub struct Clippy;

impl std::convert::TryInto<Issues> for Clippy {
    type Error = std::io::Error;

    fn try_into(self) -> Result<Issues, Self::Error> {
        trace!("prepare `cargo clippy` command");
        let mut cmd = Command::new("cargo");
        cmd.arg("clippy")
            .arg("--message-format=json")
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        debug!("execute `{:?}`", cmd);
        let issues: Issues = cmd
            .spawn()?
            .stdout
            .into_iter()
            .flat_map(|stdout| BufReader::new(stdout).lines())
            .flatten()
            .flat_map(|line| serde_json::from_str::<cargo_metadata::Message>(&line))
            .flat_map(Issue::try_from)
            .collect();
        info!("{} sonar issues created", issues.len());
        Ok(issues)
    }
}
