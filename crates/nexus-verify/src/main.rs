//! `nexus-verify <bundle.json>`: the human verdict of one evidence bundle.
//!
//! Reads one bundle (and optionally a key directory or a verifier-chosen
//! policy), verifies it with the library and prints the per-check verdict.
//! Exit codes are the stable contract documented in [`nexus_verify::exit`].

use std::process::ExitCode;

use nexus_verify::bundle::Bundle;
use nexus_verify::checkpoint_note::{CheckpointNote, CosignatureEvidence};
use nexus_verify::exit;
use nexus_verify::keydir::KeyDirectory;
use nexus_verify::policy::Policy;
use nexus_verify::verdict::{CheckStatus, Verdict, VerdictLevel};
use nexus_verify::verify::{verify_bundle_with_keys, verify_bundle_with_policy_and_cosignatures};

/// The command line help, also printed on a usage error.
const USAGE: &str = "\
usage: nexus-verify <bundle.json> [--keys <key-directory.json> | --policy <policy.json>] [--checkpoint <note>] [--json]

Verifies one NexusZT anchor evidence bundle and prints the per-check verdict.

  --keys FILE     verify the receipt key against this key directory instead of
                  the one embedded in the bundle
  --policy FILE   verify against the verifier's external trust policy (D0);
                  mutually exclusive with --keys; enforces its `require` rules
  --checkpoint FILE  read a D2 checkpoint note and use its witness cosignatures
                  as offline evidence for the witness-quorum check
  --json          print the structured verdict as JSON instead of prose

exit codes:
   0   valid
   2   usage error
   3   a file could not be read
   4   the bundle, key directory or policy is not valid JSON of its shape
   10  receipt signature failed
   11  chain link failed
   12  Merkle inclusion failed
   13  checkpoint root failed
   14  timestamp token failed
   15  key directory failed
   16  payload redaction failed
   17  offline witness quorum failed
   18  policy requirement unmet: issuer trust
   19  policy requirement unmet: trusted timestamp
   20  policy requirement unmet: witness quorum
";

/// What the command line asked for.
enum Args {
    /// Print the help and stop.
    Help,
    /// Verify one bundle.
    Run {
        /// Path of the bundle JSON.
        bundle: String,
        /// Path of a key directory overriding the embedded one.
        keys: Option<String>,
        /// Path of the verifier's external trust policy.
        policy: Option<String>,
        /// Path of a D2 checkpoint note whose cosignatures are offline evidence.
        checkpoint: Option<String>,
        /// Print the verdict as JSON.
        json: bool,
    },
}

/// Parses the arguments after the program name.
fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut bundle = None;
    let mut keys = None;
    let mut policy = None;
    let mut checkpoint = None;
    let mut json = false;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Args::Help),
            "--json" => json = true,
            "--keys" => {
                let file = args.next().ok_or("--keys needs a file name")?;
                keys = Some(file);
            }
            "--policy" => {
                let file = args.next().ok_or("--policy needs a file name")?;
                policy = Some(file);
            }
            "--checkpoint" => {
                let file = args.next().ok_or("--checkpoint needs a file name")?;
                checkpoint = Some(file);
            }
            flag if flag.starts_with('-') => return Err(format!("unknown option: {flag}")),
            file => {
                if bundle.is_some() {
                    return Err(format!("only one bundle can be verified at a time: {file}"));
                }
                bundle = Some(file.to_owned());
            }
        }
    }
    if keys.is_some() && policy.is_some() {
        return Err("--keys and --policy are mutually exclusive".to_owned());
    }
    let bundle = bundle.ok_or("a bundle file is required")?;
    Ok(Args::Run {
        bundle,
        keys,
        policy,
        checkpoint,
        json,
    })
}

fn main() -> ExitCode {
    let parsed = match parse(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("nexus-verify: {error}");
            eprint!("{USAGE}");
            return ExitCode::from(exit::USAGE);
        }
    };
    let Args::Run {
        bundle,
        keys,
        policy,
        checkpoint,
        json,
    } = parsed
    else {
        print!("{USAGE}");
        return ExitCode::from(exit::VALID);
    };

    let text = match std::fs::read_to_string(&bundle) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("nexus-verify: cannot read {bundle}: {error}");
            return ExitCode::from(exit::IO);
        }
    };
    let bundle = match Bundle::from_json(&text) {
        Ok(bundle) => bundle,
        Err(error) => {
            eprintln!("nexus-verify: {bundle}: {error}");
            return ExitCode::from(exit::MALFORMED);
        }
    };
    let directory = match keys.as_deref().map(|file| -> Result<KeyDirectory, String> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| format!("cannot read the key directory {file}: {error}"))?;
        KeyDirectory::from_json(&text).map_err(|error| format!("{file}: {error}"))
    }) {
        None => None,
        Some(Ok(directory)) => Some(directory),
        Some(Err(error)) => {
            eprintln!("nexus-verify: {error}");
            return ExitCode::from(exit::MALFORMED);
        }
    };
    let policy = match policy.as_deref().map(|file| -> Result<Policy, String> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| format!("cannot read the policy {file}: {error}"))?;
        Policy::from_json(&text).map_err(|error| format!("{file}: {error}"))
    }) {
        None => None,
        Some(Ok(policy)) => Some(policy),
        Some(Err(error)) => {
            eprintln!("nexus-verify: {error}");
            return ExitCode::from(exit::MALFORMED);
        }
    };

    let (evidence, log_vkey, log_signature) = match checkpoint.as_deref() {
        None => (Vec::new(), None, None),
        Some(file) => {
            let text = match std::fs::read_to_string(file) {
                Ok(text) => text,
                Err(error) => {
                    eprintln!("nexus-verify: cannot read the checkpoint note {file}: {error}");
                    return ExitCode::from(exit::IO);
                }
            };
            let note = match CheckpointNote::from_note_text(&text) {
                Ok(note) => note,
                Err(error) => {
                    eprintln!("nexus-verify: cannot parse the checkpoint note {file}: {error}");
                    return ExitCode::from(exit::MALFORMED);
                }
            };
            let evidence: Vec<CosignatureEvidence> = note
                .cosignatures
                .iter()
                .map(|c| CosignatureEvidence {
                    witness_id: c.witness_id.clone(),
                    body: c.body.clone(),
                    signature: c.signature.clone(),
                })
                .collect();
            // G2: look up the log vkey from the policy by the note's origin,
            // regardless of whether the note carries a log signature. A missing
            // or invalid log signature causes witnessed=false in verify_note_quorum_full.
            let log_vkey = policy.as_ref().and_then(|p| {
                p.log_for_origin(&note.body.origin)
                    .map(|log| log.to_log_vkey())
            });
            let log_signature = note.log_signature.clone();
            (evidence, log_vkey, log_signature)
        }
    };

    let verdict = if let Some(policy) = &policy {
        verify_bundle_with_policy_and_cosignatures(
            &bundle,
            policy,
            &evidence,
            log_vkey.as_ref(),
            log_signature.as_ref(),
        )
    } else {
        verify_bundle_with_keys(
            &bundle,
            directory.as_ref().or(bundle.key_directory.as_ref()),
        )
    };
    if json {
        match serde_json::to_string_pretty(&verdict) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("nexus-verify: cannot serialize the verdict: {error}");
                return ExitCode::from(exit::USAGE);
            }
        }
    } else {
        print_human(&bundle_name(&bundle), &verdict);
    }
    let failed_code = exit::of_verdict(&verdict);
    if failed_code != exit::VALID {
        return ExitCode::from(failed_code);
    }
    if let Some(policy) = &policy {
        if let Some(code) = policy_exit_code(policy, &verdict) {
            return ExitCode::from(code);
        }
    }
    ExitCode::from(exit::VALID)
}

/// Nonzero exit when a policy requirement is unmet on an otherwise valid bundle.
fn policy_exit_code(policy: &Policy, verdict: &Verdict) -> Option<u8> {
    if policy.require.issuer && verdict.reached_level() != VerdictLevel::IssuerTrusted {
        return Some(exit::POLICY_ISSUER);
    }
    if policy.require.timestamp && !verdict.is_timestamped() {
        return Some(exit::POLICY_TIMESTAMP);
    }
    if policy.require.witness_quorum > 0 && !verdict.is_witnessed() {
        return Some(exit::POLICY_WITNESS);
    }
    None
}

/// The bundle's own label: its session and sequence, for the human header.
fn bundle_name(bundle: &Bundle) -> String {
    let session = bundle.receipt.receipt["sessionId"].as_str().unwrap_or("?");
    let sequence = bundle.receipt.receipt["seq"]
        .as_u64()
        .map_or_else(|| "?".to_owned(), |seq| seq.to_string());
    format!("session {session} receipt {sequence}")
}

/// Prints the verdict as prose, one line per check plus the two claim lists.
fn print_human(name: &str, verdict: &Verdict) {
    let failed = verdict
        .checks
        .iter()
        .filter(|check| check.status == CheckStatus::Failed)
        .count();
    let state = if verdict.valid {
        "VALID".to_owned()
    } else {
        let first = verdict
            .checks
            .iter()
            .find(|check| check.status == CheckStatus::Failed)
            .map_or("?", |check| check.id);
        format!("INVALID: {failed} check(s) failed, first {first}")
    };
    println!("bundle:  {name}");
    println!("verdict: {state}");
    if let Some(level) = verdict.level {
        println!("level: {}", level.as_str());
        println!("timestamped: {}", yes_no(verdict.is_timestamped()));
        println!("witnessed: {}", yes_no(verdict.is_witnessed()));
    }
    println!("checks:");
    for check in &verdict.checks {
        let code = check
            .code
            .map_or_else(String::new, |code| format!(" [{}]", code.as_str()));
        println!(
            "  {:<12} {:<14}{code} {}",
            check.status.label(),
            check.id,
            check.detail
        );
    }
    println!("proves:");
    for claim in &verdict.proves {
        println!("  - {claim}");
    }
    println!("does not prove:");
    for claim in &verdict.does_not_prove {
        println!("  - {claim}");
    }
}

fn yes_no(flag: bool) -> &'static str {
    if flag {
        "yes"
    } else {
        "no"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args, String> {
        parse(list.iter().map(|text| (*text).to_owned()))
    }

    #[test]
    fn the_command_line_names_one_bundle() {
        assert!(matches!(
            args(&["b.json"]),
            Ok(Args::Run {
                keys: None,
                policy: None,
                checkpoint: None,
                json: false,
                ..
            })
        ));
        assert!(matches!(
            args(&["b.json", "--keys", "k.json", "--json"]),
            Ok(Args::Run {
                keys: Some(_),
                policy: None,
                checkpoint: None,
                json: true,
                ..
            })
        ));
        assert!(matches!(
            args(&["b.json", "--policy", "p.json"]),
            Ok(Args::Run {
                keys: None,
                policy: Some(_),
                checkpoint: None,
                ..
            })
        ));
        assert!(args(&["b.json", "--keys", "k.json", "--policy", "p.json"]).is_err());
        assert!(matches!(args(&["--help"]), Ok(Args::Help)));
        assert!(args(&[]).is_err());
        assert!(args(&["a.json", "b.json"]).is_err());
        assert!(args(&["--nope"]).is_err());
        assert!(args(&["--keys"]).is_err());
        assert!(args(&["--policy"]).is_err());
        assert!(args(&["--checkpoint"]).is_err());
        assert!(matches!(
            args(&["b.json", "--checkpoint", "n.json"]),
            Ok(Args::Run {
                checkpoint: Some(_),
                ..
            })
        ));
    }
}
