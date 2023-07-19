use std::path::PathBuf;

use crate::{Category, Location, Position, Severity, TextRange};

pub struct Issue;
impl crate::Issue for Issue {
    fn analyzer_id(&self) -> String {
        "fake".to_string()
    }

    fn issue_id(&self) -> String {
        "fake_issue".to_string()
    }

    fn fingerprint(&self) -> md5::Digest {
        md5::compute("sum")
    }

    fn category(&self) -> Category {
        Category::Style
    }

    fn severity(&self) -> Severity {
        Severity::Info
    }

    fn location(&self) -> Option<Location> {
        let location = Location {
            path: PathBuf::from("Cargo.lock"),
            range: TextRange {
                start: Position { line: 1, column: 1 },
                end: Position {
                    line: 2,
                    column: 42,
                },
            },
            message: "this issue is bad!".to_string(),
        };
        Some(location)
    }
}
