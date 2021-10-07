use std::process::{Command, Stdio};

use crate::sonar::Issues;

pub struct Audit;

impl std::convert::TryInto<Issues> for Audit {
    type Error = std::io::Error;

    fn try_into(self) -> Result<Issues, Self::Error> {
        let audit_cmd = Command::new("cargo")
            .arg("audit")
            .arg("--json")
            .stdout(Stdio::piped())
            .spawn()?;
        let issues: Issues = audit_cmd
            .stdout
            .map(|stdout| {
                serde_json::from_reader::<_, rustsec::report::Report>(stdout)
                    .expect("failed to be parsed as a 'rustsec::report::Report'")
            })
            .map(Issues::from)
            .unwrap_or_default();
        Ok(issues)
    }
}
