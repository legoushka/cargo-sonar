use crate::{cargo::Lockfile, sonar};
use eyre::{Context, Result};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    path::PathBuf,
};
use tracing::{debug, error, info};

const UDEPS_ENGINE: &str = "udeps";

#[derive(Debug)]
enum DependencyType {
    Normal,
    Development,
    Build,
}

impl std::fmt::Display for DependencyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DependencyType::Normal => write!(f, "normal"),
            DependencyType::Development => write!(f, "development"),
            DependencyType::Build => write!(f, "build"),
        }
    }
}

#[derive(Debug, Deserialize)]
struct OutcomeUnusedDeps {
    manifest_path: String,
    normal: BTreeSet<String>,
    development: BTreeSet<String>,
    build: BTreeSet<String>,
}

#[derive(Debug, Deserialize)]
struct Outcome {
    success: bool,
    unused_deps: BTreeMap<String, OutcomeUnusedDeps>,
    note: Option<String>,
}

pub struct Udeps<'lock> {
    json: PathBuf,
    lockfile: &'lock Lockfile,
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

    fn to_issues(&self, outcome: Outcome) -> sonar::Report {
        if outcome.success {
            return sonar::Report::default();
        }
        outcome
            .unused_deps
            .iter()
            .flat_map(|(package_id, outcome_unused)| {
                self.package_name(package_id).map(|package_name| {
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
                            debug!("{} dependency '{}' found in package '{}'", dep_type, dep, package_name);
                            let message = format!(
                                "Dependency '{}' is unused as a {} dependency in package '{}'",
                                dep, dep_type, package_name,
                            );
                            let file_path = self
                                    .lockfile
                                    .lockfile_path
                                    .to_string_lossy()
                                    .to_string();
                            let dependency = self.lockfile.dependencies.get(dep);
                            let text_range = dependency
                                .map(|ranges| &ranges.range)
                                .map(sonar::TextRange::clone)
                                .unwrap_or_else(|| {
                                    error!("failed to find a corresponding text range for this vulnerability. This is probably a bug in `cargo-sonar`, if you can please report an issue at https://gitlab.com/woshilapin/cargo-sonar/-/issues, we'd be happy to try and fix it.");
                                    sonar::TextRange {
                                        start_line: 1,
                                        end_line: 1,
                                        start_column: 0,
                                        end_column: 1,
                                    }
                                });
                            let primary_location = sonar::Location {
                                message,
                                file_path,
                                text_range,
                            };
                            sonar::Issue {
                                engine_id: UDEPS_ENGINE.to_string(),
                                rule_id: format!("{}::{}::{}", UDEPS_ENGINE, dep_type, dep),
                                severity: sonar::Severity::Info,
                                r#type: sonar::IssueType::CodeSmell,
                                primary_location,
                                secondary_locations: Vec::new(),
                            }
                        })
                })
            })
            .flatten()
            .collect()
    }

    fn package_name(&self, package_id: &str) -> Option<String> {
        package_id
            .split_ascii_whitespace()
            .next()
            .map(str::to_owned)
    }
}

impl std::convert::TryInto<sonar::Report> for Udeps<'_> {
    type Error = eyre::Error;

    fn try_into(self) -> Result<sonar::Report> {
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
