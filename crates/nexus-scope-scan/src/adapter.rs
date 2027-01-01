// SPDX-License-Identifier: Apache-2.0
//! Opt-in, shell-free CLI adapter contracts for external scanners.
//!
//! External binaries (`nuclei`, `subfinder`, `httpx`, `fingerprintx`) are
//! **disabled by default** and never invoked through a shell. Callers must
//! explicitly allowlist each scanner and pass a validated [`TargetScope`].

use serde::{Deserialize, Serialize};

use crate::target::TargetScope;
use crate::ScopeScanError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExternalScanner {
    Nuclei,
    Subfinder,
    Httpx,
    Fingerprintx,
}

impl ExternalScanner {
    #[must_use]
    pub fn binary_name(self) -> &'static str {
        match self {
            Self::Nuclei => "nuclei",
            Self::Subfinder => "subfinder",
            Self::Httpx => "httpx",
            Self::Fingerprintx => "fingerprintx",
        }
    }
}

/// Fail-closed policy controlling which optional external binaries may be prepared.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliAdapterPolicy {
    pub enabled_scanners: Vec<ExternalScanner>,
}

impl CliAdapterPolicy {
    #[must_use]
    pub fn is_enabled(&self, scanner: ExternalScanner) -> bool {
        self.enabled_scanners.contains(&scanner)
    }
}

/// Shell-free argv descriptor ready to be handed to a sandboxed runner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterCommand {
    pub program: String,
    pub args: Vec<String>,
}

impl AdapterCommand {
    /// Build a strictly validated argv command for `scanner` against `target`.
    pub fn build(
        policy: &CliAdapterPolicy,
        scope: &TargetScope,
        scanner: ExternalScanner,
        target: &str,
    ) -> Result<Self, ScopeScanError> {
        if !policy.is_enabled(scanner) {
            return Err(ScopeScanError::AdapterDisabled(
                scanner.binary_name().to_owned(),
            ));
        }
        let host = scope.validate(target)?;
        if host.starts_with('-') {
            return Err(ScopeScanError::UnsafeArgument(host));
        }
        let args = match scanner {
            ExternalScanner::Subfinder => vec!["-d".into(), host, "-silent".into(), "-json".into()],
            ExternalScanner::Httpx => vec!["-u".into(), host, "-silent".into(), "-json".into()],
            ExternalScanner::Nuclei => vec!["-u".into(), host, "-silent".into(), "-jsonl".into()],
            ExternalScanner::Fingerprintx => vec!["-t".into(), host, "--json".into()],
        };
        Ok(Self {
            program: scanner.binary_name().to_owned(),
            args,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scheduler::{ScanScheduler, ScanStatus};
    use crate::target::{AssetRecord, ScanStage};

    #[test]
    fn default_policy_disables_all_external_scanners() {
        let policy = CliAdapterPolicy::default();
        let scope = TargetScope {
            allowed_domains: vec!["example.com".into()],
        };
        assert!(matches!(
            AdapterCommand::build(&policy, &scope, ExternalScanner::Nuclei, "api.example.com"),
            Err(ScopeScanError::AdapterDisabled(_))
        ));
    }

    #[test]
    fn adapter_command_builds_shell_free_argv_and_rejects_injection() {
        let policy = CliAdapterPolicy {
            enabled_scanners: vec![ExternalScanner::Subfinder, ExternalScanner::Nuclei],
        };
        let scope = TargetScope {
            allowed_domains: vec!["example.com".into()],
        };
        let cmd =
            AdapterCommand::build(&policy, &scope, ExternalScanner::Subfinder, "API.Example.com")
                .expect("valid host must build");
        assert_eq!(cmd.program, "subfinder");
        assert_eq!(cmd.args, vec!["-d", "api.example.com", "-silent", "-json"]);

        assert!(matches!(
            AdapterCommand::build(
                &policy,
                &scope,
                ExternalScanner::Nuclei,
                "api.example.com;rm -rf /"
            ),
            Err(ScopeScanError::InvalidTarget(_))
        ));
    }

    #[test]
    fn scheduler_enforces_scope_priority_and_capacity() {
        let scope = TargetScope {
            allowed_domains: vec!["example.com".into()],
        };
        let mut sched = ScanScheduler::new(scope, 2);
        assert!(matches!(
            sched.enqueue("evil.org", ScanStage::DirScan, 1),
            Err(ScopeScanError::InvalidTarget(_))
        ));
        sched
            .enqueue("low.example.com", ScanStage::SubdomainScan, 1)
            .unwrap();
        sched
            .enqueue("high.example.com", ScanStage::VulnerabilityScan, 10)
            .unwrap();
        assert!(matches!(
            sched.enqueue("third.example.com", ScanStage::PortScan, 5),
            Err(ScopeScanError::QueueFull(2))
        ));
        let first = sched.next_task().unwrap();
        assert_eq!(first.target, "high.example.com");
        assert_eq!(first.status, ScanStatus::Running);
        let asset = AssetRecord::new("API.Example.com", Some(443), ScanStage::AssetMapping, Some("https".into()));
        assert_eq!(asset.digest_sha256.len(), 64);
    }
}
