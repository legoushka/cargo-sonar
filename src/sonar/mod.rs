mod coverage;
pub use coverage::{Coverage, File, LineToCover};
mod issue;
pub use issue::{Issue, IssueType, Issues, Location, Severity, TextRange};
