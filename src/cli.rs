use std::path::PathBuf;

#[cfg(any(
    feature = "audit",
    feature = "clippy",
    feature = "deny",
    feature = "outdated",
    feature = "udeps"
))]
#[derive(Debug, Clone, Copy, clap::ValueEnum, strum_macros::EnumString)]
pub enum Issue {
    #[cfg(feature = "audit")]
    #[strum(serialize = "audit")]
    Audit,
    #[cfg(feature = "clippy")]
    #[strum(serialize = "clippy")]
    Clippy,
    #[cfg(feature = "deny")]
    #[strum(serialize = "deny")]
    Deny,
    #[cfg(feature = "outdated")]
    #[strum(serialize = "outdated")]
    Outdated,
    #[cfg(feature = "udeps")]
    #[strum(serialize = "udeps")]
    Udeps,
}

#[cfg(any(feature = "tarpaulin"))]
#[derive(Debug, Clone, Copy, clap::ValueEnum, strum_macros::EnumString)]
pub enum Coverage {
    #[cfg(feature = "tarpaulin")]
    #[strum(serialize = "tarpaulin")]
    Tarpaulin,
}

#[derive(Debug, clap::Parser)]
#[command(version, author)]
pub struct Command {
    #[cfg(any(
        feature = "audit",
        feature = "clippy",
        feature = "deny",
        feature = "outdated",
        feature = "udeps"
    ))]
    #[arg(short, long, value_delimiter = ',')]
    pub issues: Vec<Issue>,
    #[cfg(feature = "tarpaulin")]
    #[arg(short, long)]
    pub coverage: Option<Coverage>,
    #[cfg(feature = "audit")]
    #[arg(long, default_value = "audit.json")]
    pub audit_path: PathBuf,
    #[cfg(feature = "clippy")]
    #[arg(long, default_value = "clippy.json")]
    pub clippy_path: PathBuf,
    #[cfg(feature = "deny")]
    #[arg(long, default_value = "deny.json")]
    pub deny_path: PathBuf,
    #[cfg(feature = "outdated")]
    #[arg(long, default_value = "outdated.json")]
    pub outdated_path: PathBuf,
    #[cfg(feature = "tarpaulin")]
    #[arg(long, default_value = "tarpaulin-report.json")]
    pub tarpaulin_path: PathBuf,
    #[cfg(feature = "udeps")]
    #[arg(long, default_value = "udeps.json")]
    pub udeps_path: PathBuf,
    #[arg(long, default_value = "sonar-issues.json")]
    pub issues_path: PathBuf,
    #[arg(long, default_value = "sonar-coverage.xml")]
    pub coverage_path: PathBuf,
}
