use crate::sonar::Issues;
use std::process::{Command, Stdio};
use tracing::{debug, info, trace};

pub struct Audit;

impl std::convert::TryInto<Issues> for Audit {
    type Error = std::io::Error;

    fn try_into(self) -> Result<Issues, Self::Error> {
        trace!("prepare `cargo clippy` command");
        let mut cmd = Command::new("cargo");
        cmd.arg("audit")
            .arg("--json")
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        debug!("execute `{:?}`", cmd);
        let issues: Issues = cmd
            .spawn()?
            .stdout
            .map(|stdout| {
                serde_json::from_reader::<_, rustsec::report::Report>(stdout)
                    .expect("failed to be parsed as a 'rustsec::report::Report'")
            })
            .map(Issues::from)
            .unwrap_or_default();
        info!("{} sonar issues created", issues.len());
        Ok(issues)
    }
}
