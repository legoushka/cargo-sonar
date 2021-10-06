use std::convert::TryFrom;

use cargo_metadata::Message::{self, *};
use serde::Serialize;

const CLIPPY_ENGINE: &str = "clippy";

#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Severity {
    Blocker,
    Critical,
    Major,
    Minor,
    Info,
}

impl From<&cargo_metadata::diagnostic::DiagnosticLevel> for Severity {
    fn from(level: &cargo_metadata::diagnostic::DiagnosticLevel) -> Self {
        use cargo_metadata::diagnostic::DiagnosticLevel::*;
        match level {
            Ice => Severity::Blocker,
            Error => Severity::Critical,
            Warning => Severity::Major,
            FailureNote => Severity::Minor,
            Note | Help => Severity::Info,
            _ => Severity::Info,
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IssueType {
    Bug,
    Vulnerability,
    CodeSmell,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextRange {
    start_line: usize,
    end_line: usize,
    start_column: usize,
    end_column: usize,
}

impl From<&cargo_metadata::diagnostic::DiagnosticSpan> for TextRange {
    fn from(span: &cargo_metadata::diagnostic::DiagnosticSpan) -> Self {
        Self {
            start_line: span.line_start,
            end_line: span.line_end,
            start_column: span.column_start,
            // clippy does consider the end-of-line character
            // but sonar-scanner does not and check for validity
            end_column: span.column_end - 1,
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    message: String,
    file_path: String,
    text_range: TextRange,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    engine_id: String,
    rule_id: Option<String>,
    severity: Severity,
    r#type: IssueType,
    primary_location: Location,
    secondary_locations: Vec<Location>,
}

#[derive(Debug, Default, Serialize)]
pub struct Issues {
    issues: Vec<Issue>,
}

impl Issues {
    pub fn len(&self) -> usize {
        self.issues.len()
    }
}

impl std::iter::FromIterator<Issue> for Issues {
    fn from_iter<T: IntoIterator<Item = Issue>>(iter: T) -> Self {
        Self {
            issues: iter.into_iter().collect(),
        }
    }
}

impl std::iter::IntoIterator for Issues {
    type Item = Issue;

    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.issues.into_iter()
    }
}

impl Extend<Issue> for Issues {
    fn extend<T: IntoIterator<Item = Issue>>(&mut self, iter: T) {
        self.issues.extend(iter.into_iter())
    }
}

impl TryFrom<Message> for Issue {
    type Error = String;
    fn try_from(message: Message) -> Result<Self, Self::Error> {
        if let CompilerMessage(message) = message {
            let rule_id = message
                .message
                .code
                .as_ref()
                .map(|diagnostic_code| diagnostic_code.code.clone());
            let severity = Severity::from(&message.message.level);
            let r#type = IssueType::CodeSmell;
            let (primary_location, secondary_locations) = match message.message.spans.len() {
                0 => return Err("no span defined to report an error".to_string()),
                n => {
                    let span = &message.message.spans[0];
                    let primary_location = Location {
                        message: message.message.message.clone(),
                        file_path: span.file_name.clone(),
                        text_range: TextRange::from(span),
                    };
                    let secondary_locations = (1..n)
                        .flat_map(|idx| message.message.spans.get(idx))
                        .map(|span| Location {
                            message: message.message.message.clone(),
                            file_path: span.file_name.clone(),
                            text_range: TextRange::from(span),
                        })
                        .collect();
                    (primary_location, secondary_locations)
                }
            };
            let issue = Self {
                engine_id: CLIPPY_ENGINE.to_string(),
                rule_id,
                severity,
                r#type,
                primary_location,
                secondary_locations,
            };
            Ok(issue)
        } else {
            Err("bla".to_string())
        }
    }
}

impl From<rustsec::report::Report> for Issues {
    fn from(_: rustsec::report::Report) -> Self {
        Self::default()
    }
}
