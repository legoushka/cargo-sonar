use crate::{cargo::Lockfile, sonar};
use eyre::{Context, Result};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    path::PathBuf,
};
use tracing::{debug, info};

const UDEPS_ENGINE: &str = "udeps";

#[derive(Debug, strum::Display)]
enum DependencyType {
    #[strum(serialize = "normal")]
    Normal,
    #[strum(serialize = "development")]
    Development,
    #[strum(serialize = "build")]
    Build,
}

#[derive(Debug, Deserialize)]
// ALLOW: Unused fields are part of the deserialized schema from 'cargo-udeps'
#[allow(dead_code)]
struct OutcomeUnusedDeps {
    manifest_path: String,
    normal: BTreeSet<String>,
    development: BTreeSet<String>,
    build: BTreeSet<String>,
}

#[derive(Debug, Deserialize)]
// ALLOW: Unused fields are part of the deserialized schema from 'cargo-udeps'
#[allow(dead_code)]
struct Outcome {
    success: bool,
    unused_deps: BTreeMap<String, OutcomeUnusedDeps>,
    note: Option<String>,
}

pub struct Udeps<'lock> {
    json: PathBuf,
    lockfile: &'lock Lockfile,
}

fn extract_package_name(package_id: &str) -> Option<String> {
    package_id
        .split_ascii_whitespace()
        .next()
        .map(str::to_owned)
}

impl<'lock> Udeps<'lock> {
    pub fn new<P>(json: P, lockfile: &'lock Lockfile) -> Self
    where
        P: Into<PathBuf>,
    {
        Self {
            json: json.into(),
            lockfile,
        }
    }

    #[allow(clippy::needless_pass_by_value)]
    fn to_issues(&self, outcome: Outcome) -> sonar::Issues {
        if outcome.success {
            return sonar::Issues::default();
        }
        outcome
            .unused_deps
            .iter()
            .filter_map(|(package_id, outcome_unused)| {
                extract_package_name(package_id).map(|package_name| {
                    outcome_unused
                        .normal
                        .iter()
                        .map(|normal_dep| (DependencyType::Normal, normal_dep))
                        .chain(
                            outcome_unused.development.iter().map(|development_dep| {
                                (DependencyType::Development, development_dep)
                            }),
                        )
                        .chain(
                            outcome_unused
                                .build
                                .iter()
                                .map(|build_dep| (DependencyType::Build, build_dep)),
                        )
                        .map(move |(dep_type, dep)| {
                            debug!(
                                "{} dependency '{}' found in package '{}'",
                                dep_type, dep, package_name
                            );
                            let message = format!(
                                "Dependency '{}' is unused as a {} dependency in package '{}'",
                                dep, dep_type, package_name,
                            );
                            let file_path =
                                self.lockfile.lockfile_path.to_string_lossy().to_string();
                            let text_range = self.lockfile.dependency_range(dep);
                            let primary_location = sonar::Location {
                                message,
                                file_path,
                                text_range,
                            };
                            sonar::Issue {
                                engine_id: UDEPS_ENGINE.to_owned(),
                                rule_id: format!("{}::{}::{}", UDEPS_ENGINE, dep_type, dep),
                                severity: sonar::Severity::Info,
                                r#type: sonar::Type::CodeSmell,
                                primary_location,
                                secondary_locations: Vec::new(),
                            }
                        })
                })
            })
            .flatten()
            .collect()
    }
}

impl std::convert::TryInto<sonar::Issues> for Udeps<'_> {
    type Error = eyre::Error;

    fn try_into(self) -> Result<sonar::Issues> {
        let file = File::open(&self.json).with_context(|| {
            format!(
                "failed to open 'cargo-udeps' report from '{:?}' file",
                self.json
            )
        })?;
        let outcome = serde_json::from_reader::<_, Outcome>(file)
            .context("failed to be parsed as a 'rustsec::report::Report'")?;
        let issues = self.to_issues(outcome);
        info!("{} sonar issues created", issues.len());
        Ok(issues)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Write as _;
    use test_log::test;

    use crate::{
        sonar::{Issues, Severity, Type},
        udeps::Udeps,
    };

    #[test]
    fn single_issue() {
        let json = r##"{
          "success": false,
          "unused_deps": {
            "useless 0.1.0 (path+file:///tmp/useless)": {
              "manifest_path": "/tmp/useless/Cargo.toml",
              "normal": [
                "if_chain"
              ],
              "development": [],
              "build": []
            }
          },
          "note": "Note: They might be false-positive.\n      For example, `cargo-udeps` cannot detect usage of crates that are only used in doc-tests.\n
              To ignore some dependencies, write `package.metadata.cargo-udeps.ignore` in Cargo.toml.\n"
        }"##;
        let json = json.to_owned().replace('\n', "");
        let mut udeps_json = tempfile::NamedTempFile::new().unwrap();
        write!(udeps_json, "{}", json).unwrap();

        let cargo_lock = r##"
            # This file is automatically @generated by Cargo.
            # It is not intended for manual editing.
            version = 3

            [[package]]
            name = "useless"
            version = "0.1.0"
            dependencies = [
             "if_chain",
            ]

            [[package]]
            name = "if_chain"
            version = "1.0.0"
            source = "registry+https://github.com/rust-lang/crates.io-index"
            checksum = "c3360c7b59e5ffa2653671fb74b4741a5d343c03f331c0a4aeda42b5c2b0ec7d"
        "##;
        let mut cargo_lock_toml = tempfile::NamedTempFile::new().unwrap();
        write!(cargo_lock_toml, "{}", cargo_lock).unwrap();

        let lockfile = crate::cargo::Lockfile::try_from(cargo_lock_toml.path()).unwrap();

        let udeps = Udeps::new(udeps_json.path(), &lockfile);
        let issues: Issues = udeps.try_into().unwrap();
        assert_eq!(issues.len(), 1);
        let mut issues_iter = issues.into_iter();
        let issue = issues_iter.next().unwrap();
        assert_eq!(issue.engine_id, "udeps");
        assert_eq!(issue.rule_id, "udeps::normal::if_chain");
        assert!(matches!(issue.severity, Severity::Info));
        assert!(matches!(issue.r#type, Type::CodeSmell));
        assert_eq!(
            issue.primary_location.file_path,
            cargo_lock_toml.path().to_str().unwrap()
        );
        assert_eq!(
            issue.primary_location.message,
            "Dependency 'if_chain' is unused as a normal dependency in package 'useless'"
        );
        assert_eq!(issue.primary_location.text_range.start_line, 1);
        assert_eq!(issue.primary_location.text_range.end_line, 1);
        assert_eq!(issue.primary_location.text_range.start_column, 0);
        assert_eq!(issue.primary_location.text_range.end_column, 1);
    }
}
