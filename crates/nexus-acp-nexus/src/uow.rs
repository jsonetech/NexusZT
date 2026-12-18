// SPDX-License-Identifier: Apache-2.0
#![allow(missing_docs)]

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageRef {
    pub seq: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitProof {
    pub seq_range: (u64, u64),
    pub terminal_hash: [u8; 32],
}

#[derive(Debug, PartialEq, Eq)]
pub enum WorkError {
    EmptyBatch,
    Io(String),
}

/// Pure staging batch for a single session.
/// `stage_observation` returns `StageRef` (no durability barrier).
/// `commit` flushes and `fsync`s the batch, returning `CommitProof`.
pub struct SessionWork {
    session_file: PathBuf,
    staged_lines: Vec<String>,
    first_seq: Option<u64>,
    last_seq: u64,
    terminal_hash: [u8; 32],
}

impl SessionWork {
    pub fn begin(session_file: PathBuf, terminal_hash: [u8; 32]) -> Self {
        Self {
            session_file,
            staged_lines: Vec::new(),
            first_seq: None,
            last_seq: 0,
            terminal_hash,
        }
    }

    pub fn stage_observation(&mut self, seq: u64, line: String) -> StageRef {
        if self.first_seq.is_none() {
            self.first_seq = Some(seq);
        }
        self.last_seq = seq;
        self.staged_lines.push(line);
        StageRef { seq }
    }

    pub fn stage_decision(&mut self, seq: u64, line: String, hash: [u8; 32]) {
        if self.first_seq.is_none() {
            self.first_seq = Some(seq);
        }
        self.last_seq = seq;
        self.terminal_hash = hash;
        self.staged_lines.push(line);
    }

    pub fn commit(self) -> Result<CommitProof, WorkError> {
        let first = self.first_seq.ok_or(WorkError::EmptyBatch)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.session_file)
            .map_err(|e| WorkError::Io(e.to_string()))?;

        for line in &self.staged_lines {
            writeln!(file, "{line}").map_err(|e| WorkError::Io(e.to_string()))?;
        }
        file.sync_all().map_err(|e| WorkError::Io(e.to_string()))?;

        Ok(CommitProof {
            seq_range: (first, self.last_seq),
            terminal_hash: self.terminal_hash,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_commit_persists_observations_and_decision() {
        let dir = std::env::temp_dir().join("nx_uow_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("session_1.jsonl");
        let _ = std::fs::remove_file(&path);

        let mut work = SessionWork::begin(path.clone(), [0u8; 32]);
        let obs = work.stage_observation(1, r#"{"seq":1,"kind":"observation"}"#.into());
        assert_eq!(obs.seq, 1);
        work.stage_decision(2, r#"{"seq":2,"kind":"decision"}"#.into(), [7u8; 32]);

        let proof = work.commit().expect("commit must succeed");
        assert_eq!(proof.seq_range, (1, 2));
        assert_eq!(proof.terminal_hash, [7u8; 32]);

        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content.lines().count(), 2);
        let _ = std::fs::remove_file(&path);
    }
}
