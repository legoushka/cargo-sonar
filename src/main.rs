mod audit;
use crate::audit::Audit;
mod clippy;
use crate::clippy::Clippy;
mod sonar;
use crate::sonar::Issues;

use std::convert::TryInto;

fn main() {
    println!("running clippy");
    let clippy_issues: Issues = Clippy.try_into().unwrap();
    println!("running audit");
    let audit_issues: Issues = Audit.try_into().unwrap();
    let mut issues = clippy_issues;
    issues.extend(audit_issues);
    let file = std::fs::File::create("sonar.json").unwrap();
    println!("writing {} issues", issues.len());
    serde_json::to_writer_pretty(file, &issues).unwrap();
}
