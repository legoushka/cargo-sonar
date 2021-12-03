mod coverage;
pub use coverage::{Coverage, File, LineToCover};
mod issue;
pub use issue::{Issue, Type, Issues, Location, Severity, TextRange};
