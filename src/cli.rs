use clap::Parser;
use std::path::PathBuf;

#[cfg(any(
    feature = "audit",
    feature = "clippy",
    feature = "deny",
    feature = "outdated",
    feature = "udeps"
))]
#[derive(Debug)]
pub enum Issue {
    #[cfg(feature = "audit")]
    Audit,
    #[cfg(feature = "clippy")]
    Clippy,
    #[cfg(feature = "deny")]
    Deny,
    #[cfg(feature = "outdated")]
    Outdated,
    #[cfg(feature = "udeps")]
    Udeps,
}

#[cfg(any(
    feature = "audit",
    feature = "clippy",
    feature = "deny",
    feature = "outdated",
    feature = "udeps"
))]
impl std::str::FromStr for Issue {
    type Err = eyre::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let issue = match s.to_lowercase().as_str() {
            #[cfg(feature = "audit")]
            "audit" => Issue::Audit,
            #[cfg(feature = "clippy")]
            "clippy" => Issue::Clippy,
            #[cfg(feature = "deny")]
            "deny" => Issue::Deny,
            #[cfg(feature = "outdated")]
            "outdated" => Issue::Outdated,
            #[cfg(feature = "udeps")]
            "udeps" => Issue::Udeps,
            _ => eyre::bail!("issue '{}' is not supported.", s),
        };
        Ok(issue)
    }
}

#[cfg(any(feature = "tarpaulin"))]
#[derive(Debug)]
pub enum Coverage {
    #[cfg(feature = "tarpaulin")]
    Tarpaulin,
}

#[cfg(any(feature = "tarpaulin"))]
impl std::str::FromStr for Coverage {
    type Err = eyre::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let coverage = match s.to_lowercase().as_str() {
            #[cfg(feature = "tarpaulin")]
            "tarpaulin" => Coverage::Tarpaulin,
            _ => eyre::bail!("coverage '{}' is not supported.", s),
        };
        Ok(coverage)
    }
}

#[derive(Debug, Parser)]
#[clap(version, author)]
pub struct Command {
    #[cfg(any(
        feature = "audit",
        feature = "clippy",
        feature = "deny",
        feature = "outdated",
        feature = "udeps"
    ))]
    #[clap(short, long, value_delimiter = ',')]
    pub issues: Vec<Issue>,
    #[cfg(feature = "tarpaulin")]
    #[clap(short, long)]
    pub coverage: Option<Coverage>,
    #[cfg(feature = "audit")]
    #[clap(long, default_value = "audit.json")]
    pub audit_path: PathBuf,
    #[cfg(feature = "clippy")]
    #[clap(long, default_value = "clippy.json")]
    pub clippy_path: PathBuf,
    #[cfg(feature = "deny")]
    #[clap(long, default_value = "deny.json")]
    pub deny_path: PathBuf,
    #[cfg(feature = "outdated")]
    #[clap(long, default_value = "outdated.json")]
    pub outdated_path: PathBuf,
    #[cfg(feature = "tarpaulin")]
    #[clap(long, default_value = "tarpaulin-report.json")]
    pub tarpaulin_path: PathBuf,
    #[cfg(feature = "udeps")]
    #[clap(long, default_value = "udeps.json")]
    pub udeps_path: PathBuf,
    #[clap(long, default_value = "sonar-issues.json")]
    pub issues_path: PathBuf,
    #[clap(long, default_value = "sonar-coverage.xml")]
    pub coverage_path: PathBuf,
}
