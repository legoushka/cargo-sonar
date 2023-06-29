use crate::sonar;
use cargo_metadata::{
    diagnostic::{DiagnosticLevel, DiagnosticSpan},
    Message,
};
use eyre::Context as _;
use skip_error::SkipError as _;
use std::{
    fs::File,
    io::{BufRead as _, BufReader},
    path::PathBuf,
};
use tracing::{error, info};

const CLIPPY_ENGINE: &str = "clippy";

#[derive(Debug)]
pub struct Clippy {
    json: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no span defined to report an error")]
    NoSpan,
    #[error("the message of type '{0}' are not handled")]
    InvalidMessage(&'static str),
}

impl From<&DiagnosticLevel> for sonar::Severity {
    fn from(level: &DiagnosticLevel) -> Self {
        match *level {
            DiagnosticLevel::Ice => sonar::Severity::Blocker,
            DiagnosticLevel::Error => sonar::Severity::Critical,
            DiagnosticLevel::Warning => sonar::Severity::Major,
            DiagnosticLevel::FailureNote => sonar::Severity::Minor,
            _ => sonar::Severity::Info,
        }
    }
}

impl From<&DiagnosticSpan> for sonar::TextRange {
    fn from(span: &DiagnosticSpan) -> Self {
        Self {
            start_line: span.line_start,
            end_line: span.line_end,
            // FIXME: we should actually check if spans have a column bound on
            // an line end and remove 1 if this is the case.
            // clippy does consider the end-of-line character
            // but sonar-scanner does not and check for validity
            start_column: span.column_start.saturating_sub(1),
            end_column: span.column_end.saturating_sub(1),
        }
    }
}

// ALLOW: 'CompilerMessage' has already been ruled out above,
// so this will never panic
#[allow(clippy::panic_in_result_fn)]
impl TryFrom<Message> for sonar::Issue {
    type Error = Error;
    fn try_from(message: Message) -> Result<Self, Self::Error> {
        if let Message::CompilerMessage(message) = message {
            let rule_id = message.message.code.as_ref().map_or_else(
                || String::from("clippy"),
                |diagnostic_code| diagnostic_code.code.clone(),
            );
            let severity = sonar::Severity::from(&message.message.level);
            let r#type = sonar::Type::CodeSmell;
            let (primary_location, secondary_locations) = match message.message.spans.len() {
                0 => return Err(Error::NoSpan),
                n => {
                    let span = message.message.spans.get(0).ok_or(Error::NoSpan)?;
                    let primary_location = sonar::Location {
                        message: message.message.message.clone(),
                        file_path: span.file_name.clone(),
                        text_range: sonar::TextRange::from(span),
                    };
                    let secondary_locations = (1..n)
                        .filter_map(|idx| message.message.spans.get(idx))
                        .map(|span| sonar::Location {
                            message: message.message.message.clone(),
                            file_path: span.file_name.clone(),
                            text_range: sonar::TextRange::from(span),
                        })
                        .collect();
                    (primary_location, secondary_locations)
                }
            };
            let issue = Self {
                engine_id: CLIPPY_ENGINE.to_owned(),
                rule_id,
                severity,
                r#type,
                primary_location,
                secondary_locations,
            };
            Ok(issue)
        } else {
            let kind = match message {
                Message::CompilerArtifact(_) => "compiler-artifact",
                Message::CompilerMessage(_) => {
                    unreachable!("'CompilerMessage' has already been parsed above")
                }
                Message::BuildScriptExecuted(_) => "build-script-executed",
                Message::BuildFinished(_) => "build-finished",
                Message::TextLine(_) => "text-line",
                _ => "unknown",
            };
            Err(Error::InvalidMessage(kind))
        }
    }
}

impl Clippy {
    pub fn new<P>(json: P) -> Self
    where
        P: Into<PathBuf>,
    {
        Self { json: json.into() }
    }
}

impl std::convert::TryInto<sonar::Issues> for Clippy {
    type Error = eyre::Error;

    fn try_into(self) -> Result<sonar::Issues, Self::Error> {
        let file = File::open(&self.json).with_context(|| {
            format!(
                "failed to open 'cargo-clippy' report from '{:?}' file",
                self.json
            )
        })?;
        let reader = BufReader::new(file);
        let issues: sonar::Issues = reader
            .lines()
            .flatten()
            .flat_map(|line| serde_json::from_str::<cargo_metadata::Message>(&line))
            .map(sonar::Issue::try_from)
            .skip_error_and_debug()
            .collect();
        info!("{} sonar issues created", issues.len());
        Ok(issues)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        clippy::Clippy,
        sonar::{Issues, Severity, Type},
    };
    use std::io::Write as _;
    use test_log::test;

    #[test]
    fn single_issue() -> Result<(), Box<dyn std::error::Error + 'static>> {
        let json = r##"{
          "reason": "compiler-message",
          "package_id": "cargo-sonar 0.15.0 (path+file:///home/woshilapin/projects/woshilapin/cargo-sonar)",
          "manifest_path": "/home/woshilapin/projects/woshilapin/cargo-sonar/Cargo.toml",
          "target": {
            "kind": [
              "bin"
            ],
            "crate_types": [
              "bin"
            ],
            "name": "cargo-sonar",
            "src_path": "/home/woshilapin/projects/woshilapin/cargo-sonar/src/main.rs",
            "edition": "2021",
            "doc": true,
            "doctest": false,
            "test": true
          },
          "message": {
            "rendered": "warning: used `unimplemented!()`, `unreachable!()`, `todo!()`, `panic!()` or assertion in a function that returns `Result`\n   --> src/clippy.rs:156:5\n    |\n156 |     #[test]\n    |     ^^^^^^^\n    |\n    = help: `unimplemented!()`, `unreachable!()`, `todo!()`, `panic!()` or assertions should not be used in a function that returns `Result` as `Result` is expected to return an error instead of crashing\nnote: return Err() instead of panicking\n   --> src/clippy.rs:206:9\n    |\n206 |         assert_eq!(sonar_issues.len(), 1);\n    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\n    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#panic_in_result_fn\nnote: the lint level is defined here\n   --> src/main.rs:26:5\n    |\n26  |     clippy::panic_in_result_fn,\n    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^\n    = note: this warning originates in the attribute macro `test` (in Nightly builds, run with -Z macro-backtrace for more info)\n\n",
            "children": [
              {
                "children": [],
                "code": null,
                "level": "help",
                "message": "`unimplemented!()`, `unreachable!()`, `todo!()`, `panic!()` or assertions should not be used in a function that returns `Result` as `Result` is expected to return an error instead of crashing",
                "rendered": null,
                "spans": []
              },
              {
                "children": [],
                "code": null,
                "level": "note",
                "message": "return Err() instead of panicking",
                "rendered": null,
                "spans": [
                  {
                    "byte_end": 6887,
                    "byte_start": 6854,
                    "column_end": 42,
                    "column_start": 9,
                    "expansion": null,
                    "file_name": "src/clippy.rs",
                    "is_primary": true,
                    "label": null,
                    "line_end": 206,
                    "line_start": 206,
                    "suggested_replacement": null,
                    "suggestion_applicability": null,
                    "text": [
                      {
                        "highlight_end": 42,
                        "highlight_start": 9,
                        "text": "        assert_eq!(sonar_issues.len(), 1);"
                      }
                    ]
                  }
                ]
              },
              {
                "children": [],
                "code": null,
                "level": "help",
                "message": "for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#panic_in_result_fn",
                "rendered": null,
                "spans": []
              },
              {
                "children": [],
                "code": null,
                "level": "note",
                "message": "the lint level is defined here",
                "rendered": null,
                "spans": [
                  {
                    "byte_end": 757,
                    "byte_start": 731,
                    "column_end": 31,
                    "column_start": 5,
                    "expansion": null,
                    "file_name": "src/main.rs",
                    "is_primary": true,
                    "label": null,
                    "line_end": 26,
                    "line_start": 26,
                    "suggested_replacement": null,
                    "suggestion_applicability": null,
                    "text": [
                      {
                        "highlight_end": 31,
                        "highlight_start": 5,
                        "text": "    clippy::panic_in_result_fn,"
                      }
                    ]
                  }
                ]
              }
            ],
            "code": {
              "code": "clippy::panic_in_result_fn",
              "explanation": null
            },
            "level": "warning",
            "message": "used `unimplemented!()`, `unreachable!()`, `todo!()`, `panic!()` or assertion in a function that returns `Result`",
            "spans": [
              {
                "byte_end": 5238,
                "byte_start": 5231,
                "column_end": 12,
                "column_start": 5,
                "expansion": {
                  "def_site_span": {
                    "byte_end": 2153,
                    "byte_start": 2089,
                    "column_end": 65,
                    "column_start": 1,
                    "expansion": null,
                    "file_name": "/home/woshilapin/.cargo/registry/src/index.crates.io-6f17d22bba15001f/test-log-0.2.12/src/lib.rs",
                    "is_primary": false,
                    "label": null,
                    "line_end": 82,
                    "line_start": 82,
                    "suggested_replacement": null,
                    "suggestion_applicability": null,
                    "text": [
                      {
                        "highlight_end": 65,
                        "highlight_start": 1,
                        "text": "pub fn test(attr: TokenStream, item: TokenStream) -> TokenStream {"
                      }
                    ]
                  },
                  "macro_decl_name": "#[test]",
                  "span": {
                    "byte_end": 5238,
                    "byte_start": 5231,
                    "column_end": 12,
                    "column_start": 5,
                    "expansion": null,
                    "file_name": "src/clippy.rs",
                    "is_primary": false,
                    "label": null,
                    "line_end": 156,
                    "line_start": 156,
                    "suggested_replacement": null,
                    "suggestion_applicability": null,
                    "text": [
                      {
                        "highlight_end": 12,
                        "highlight_start": 5,
                        "text": "    #[test]"
                      }
                    ]
                  }
                },
                "file_name": "src/clippy.rs",
                "is_primary": true,
                "label": null,
                "line_end": 156,
                "line_start": 156,
                "suggested_replacement": null,
                "suggestion_applicability": null,
                "text": [
                  {
                    "highlight_end": 12,
                    "highlight_start": 5,
                    "text": "    #[test]"
                  }
                ]
              }
            ]
          }
        }"##;
        let json = json.to_owned().replace('\n', "");
        let mut clippy_json = tempfile::NamedTempFile::new()?;
        write!(clippy_json, "{}", json)?;

        let clippy = Clippy::new(clippy_json.path());
        let issues: Issues = clippy.try_into()?;
        assert_eq!(issues.len(), 1);
        let mut issues_iter = issues.into_iter();
        let issue = issues_iter.next().unwrap();
        assert_eq!(issue.engine_id, "clippy");
        assert_eq!(issue.rule_id, "clippy::panic_in_result_fn");
        assert!(matches!(issue.severity, Severity::Major));
        assert!(matches!(issue.r#type, Type::CodeSmell));
        assert_eq!(issue.primary_location.file_path, "src/clippy.rs");
        assert_eq!(issue.primary_location.message, "used `unimplemented!()`, `unreachable!()`, `todo!()`, `panic!()` or assertion in a function that returns `Result`");
        assert_eq!(issue.primary_location.text_range.start_line, 156);
        assert_eq!(issue.primary_location.text_range.start_line, 156);
        assert_eq!(issue.primary_location.text_range.end_line, 156);
        assert_eq!(issue.primary_location.text_range.start_column, 4);
        assert_eq!(issue.primary_location.text_range.end_column, 11);
        Ok(())
    }
}
