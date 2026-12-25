//! Which changes Firda has to read before they go on (D10, R12).
//!
//! Fixed rules on file names decide, never the AI: a rule gives the same answer every time and can be read here. The
//! kinds are the ones where a mistake is expensive or hard to take back. Everything else passes without a stop, because
//! a stop on every change is one nobody reads.

use std::collections::BTreeMap;
use workspace_api::repos::{FileChange, FileStatus, Risk, RiskKind};

pub fn risks(files: &[FileChange]) -> Vec<Risk> {
    let mut found: BTreeMap<RiskKind, Vec<String>> = BTreeMap::new();
    for file in files {
        if let Some(kind) = kind_of(file) {
            found.entry(kind).or_default().push(file.path.clone());
        }
    }
    found.into_iter().map(|(kind, files)| Risk { kind, files }).collect()
}

fn kind_of(file: &FileChange) -> Option<RiskKind> {
    if is_test(&file.path) {
        return (file.status == FileStatus::Deleted).then_some(RiskKind::RemovedTests);
    }
    let path = file.path.to_lowercase();
    let name = path.rsplit('/').next().unwrap_or(&path);
    let words = words(&file.path);
    let has = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    if name.ends_with(".sql") || has(&["migration", "migrations", "flyway", "liquibase", "changelogs"]) {
        Some(RiskKind::Database)
    } else if is_code(name) && has(&SECURITY) {
        Some(RiskKind::Security)
    } else if is_code(name) && has(&["controller", "openapi", "swagger"])
        || name.ends_with(".proto")
        || name.ends_with(".graphql")
        || name.contains("openapi")
    {
        Some(RiskKind::Api)
    } else if is_configuration(&path, name) {
        Some(RiskKind::Configuration)
    } else {
        None
    }
}

const SECURITY: [&str; 25] = [
    "auth",
    "authentication",
    "authenticate",
    "authorization",
    "authorize",
    "login",
    "logout",
    "security",
    "permission",
    "permissions",
    "password",
    "token",
    "jwt",
    "oauth",
    "oauth2",
    "oidc",
    "saml",
    "csrf",
    "xsrf",
    "cors",
    "crypto",
    "encryption",
    "secret",
    "credential",
    "credentials",
];

fn is_code(name: &str) -> bool {
    ["java", "kt", "ts", "js", "py", "rs", "go", "cs", "rb", "php"]
        .iter()
        .any(|end| name.rsplit('.').next() == Some(end))
}

fn is_configuration(path: &str, name: &str) -> bool {
    let ends = |list: &[&str]| list.iter().any(|end| name.ends_with(end));
    let settings = ends(&[".yml", ".yaml", ".properties", ".cfg", ".toml", ".conf", ".env"]);
    let deploys = ["helm/", "charts/", "k8s/", "kubernetes/", ".github/workflows/", "deploy/"];
    name.starts_with("dockerfile")
        || name.starts_with("jenkinsfile")
        || name.starts_with("docker-compose")
        || name.starts_with("environment.")
        || deploys.iter().any(|folder| path.starts_with(folder) || path.contains(&format!("/{folder}")))
        || settings && !path.contains("/i18n/") && !path.contains("messages")
}

/// Whether a file only checks other code.
pub fn is_test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.split('.').next().unwrap_or(name);
    ["Test", "Tests", "IT", "Spec"].iter().any(|end| stem.ends_with(end))
        || [".spec.", ".test.", ".cy.", "_test.", "test_"].iter().any(|mark| name.contains(mark))
        || path.split('/').any(|folder| ["test", "tests", "e2e", "cypress", "__tests__"].contains(&folder))
}

/// Splits `src/LoginFilter.java` into src, login, filter, java. Whole words, because `auth` is also in "author".
fn words(path: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut before = ' ';
    for sign in path.chars() {
        let starts = !sign.is_alphanumeric() || (sign.is_uppercase() && before.is_lowercase());
        if starts && words.last().is_some_and(|word| !word.is_empty()) {
            words.push(String::new());
        }
        if let (true, Some(word)) = (sign.is_alphanumeric(), words.last_mut()) {
            word.extend(sign.to_lowercase());
        }
        before = sign;
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(path: &str, status: FileStatus) -> Option<RiskKind> {
        kind_of(&FileChange { path: path.to_owned(), status, lines: None })
    }

    #[test]
    fn expensive_mistakes_are_marked() {
        let cases = [
            ("dspace-api/src/main/resources/db/migration/V7__orders.sql", RiskKind::Database),
            ("server/src/main/java/app/security/StatelessLoginFilter.java", RiskKind::Security),
            ("src/app/core/auth/auth.service.ts", RiskKind::Security),
            ("server/src/main/java/app/OrderController.java", RiskKind::Api),
            ("dspace/config/dspace.cfg", RiskKind::Configuration),
            ("deploy/Jenkinsfile", RiskKind::Configuration),
        ];
        for (path, expected) in cases {
            assert_eq!(kind(path, FileStatus::Modified), Some(expected), "{path}");
        }
    }

    #[test]
    fn ordinary_files_pass() {
        for path in
            ["src/app/authority/AuthorService.java", "src/assets/i18n/en.yml", "README.md", "src/app/menu.component.ts"]
        {
            assert_eq!(kind(path, FileStatus::Modified), None, "{path}");
        }
    }

    #[test]
    fn a_test_matters_only_when_it_is_removed() {
        for path in ["src/app/core/auth/auth.service.spec.ts", "api/src/test/java/LoginIT.java", "e2e/login.ts"] {
            assert_eq!(kind(path, FileStatus::Modified), None, "{path}");
            assert_eq!(kind(path, FileStatus::Deleted), Some(RiskKind::RemovedTests), "{path}");
        }
    }
}
