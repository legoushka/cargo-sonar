use crate::Issue as _;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(dead_code)]
pub enum Severity {
    Blocker,
    Critical,
    Major,
    Minor,
    Info,
}

impl From<crate::Severity> for Severity {
    fn from(severity: crate::Severity) -> Self {
        match severity {
            crate::Severity::Blocker => Self::Blocker,
            crate::Severity::Critical => Self::Critical,
            crate::Severity::Major => Self::Major,
            crate::Severity::Minor => Self::Minor,
            crate::Severity::Info => Self::Info,
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
// ALLOW: Unused fields are part of the serialized schema for 'sonar-scanner'
#[allow(dead_code)]
pub enum Type {
    Bug,
    Vulnerability,
    CodeSmell,
}

impl From<crate::Category> for Type {
    fn from(category: crate::Category) -> Self {
        match category {
            crate::Category::Bug => Self::Bug,
            crate::Category::Complexity
            | crate::Category::Duplication
            | crate::Category::Performance
            | crate::Category::Style => Self::CodeSmell,
            crate::Category::Security => Self::Vulnerability,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextRange {
    pub start_line: usize,
    pub end_line: usize,
    pub start_column: usize,
    pub end_column: usize,
}

impl From<crate::TextRange> for TextRange {
    fn from(range: crate::TextRange) -> Self {
        Self {
            start_line: range.start.line,
            end_line: range.end.line,
            start_column: range.start.column,
            end_column: range.end.column,
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub message: String,
    pub file_path: String,
    pub text_range: TextRange,
}

impl From<crate::Location> for Location {
    fn from(location: crate::Location) -> Self {
        Self {
            message: location.message,
            file_path: location.path.to_str().map(ToOwned::to_owned).unwrap(),
            text_range: TextRange::from(location.range),
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub engine_id: String,
    pub rule_id: String,
    pub severity: Severity,
    pub r#type: Type,
    pub primary_location: Location,
    pub secondary_locations: Vec<Location>,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Issues {
    issues: Vec<Issue>,
}

impl Issues {
    /// Give the number of generated issues
    #[must_use]
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.issues.len()
    }
}

impl FromIterator<Issue> for Issues {
    fn from_iter<T: IntoIterator<Item = Issue>>(issues: T) -> Self {
        Self {
            issues: issues.into_iter().collect(),
        }
    }
}

#[derive(Debug)]
pub struct Sonar;

impl<'c> crate::FromIssues<'c> for Sonar {
    type Report = Issues;

    fn from_issues(issues: impl IntoIterator<Item = crate::IssueType<'c>>) -> Self::Report {
        issues
            .into_iter()
            .filter_map(|issue| {
                issue.location().map(|location| Issue {
                    engine_id: issue.analyzer_id(),
                    rule_id: issue.issue_uid(),
                    severity: Severity::from(issue.severity()),
                    r#type: Type::from(issue.category()),
                    primary_location: Location::from(location),
                    secondary_locations: issue
                        .other_locations()
                        .into_iter()
                        .map(Location::from)
                        .collect(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Severity, Sonar, Type};
    use crate::{test::Issue, FromIssues as _, IssueType};
    use test_log::test;

    #[test]
    fn simple_issue() {
        let issues = Sonar::from_issues(vec![IssueType::Test(Issue)]);
        let issue = &issues.issues[0];
        assert_eq!(issue.engine_id, "fake");
        assert_eq!(issue.rule_id, "fake::fake_issue");
        assert!(matches!(issue.severity, Severity::Info));
        assert!(matches!(issue.r#type, Type::CodeSmell));
        assert_eq!(issue.primary_location.message, "this issue is bad!");
        assert_eq!(issue.primary_location.file_path, "Cargo.lock");
        assert_eq!(issue.primary_location.text_range.start_line, 1);
        assert_eq!(issue.primary_location.text_range.end_line, 2);
        assert_eq!(issue.primary_location.text_range.start_column, 1);
        assert_eq!(issue.primary_location.text_range.end_column, 42);
        assert!(issue.secondary_locations.is_empty());
    }
}
