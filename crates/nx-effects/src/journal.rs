//! Journal append-only encadenado por SHA-256. ack SOLO tras fsync.
//! Línea completa corrupta ⇒ apertura RECHAZADA (I11). Cola parcial (torn write)
//! ⇒ truncada a prefijo válido + señalada para sello de gap (I12). Fence monótono (I13).
use crate::sha256_hex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

pub mod sync {
    #[cfg(not(loom))] pub use std::sync::{Arc, Mutex};
    #[cfg(loom)] pub use loom::sync::{Arc, Mutex};
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub seq: u64, pub ts: u64, pub fence: u64,
    pub kind: String, pub payload: Value,
    pub prev_hash: String, pub hash: String,
}

impl Entry {
    pub fn compute_hash(mut self) -> Self {
        self.hash = String::new();
        self.hash = sha256_hex(&serde_json::to_vec(&self).expect("entry"));
        self
    }
}

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("línea completa corrupta en seq {0}: journal rechazado (I11)")] Corrupt(u64),
    #[error("fence obsoleto: {given} < {current} (I13)")] StaleFence { given: u64, current: u64 },
    #[error("io: {0}")] Io(String),
}

#[derive(Debug)]
pub struct FileJournal {
    file: File,
    entries: Vec<Entry>,
    fence: u64,
    /// Bytes de cola parcial truncados en la apertura (>0 ⇒ sellar gap, I12).
    pub torn_tail_bytes: u64,
}

impl FileJournal {
    pub fn open(path: &Path) -> Result<Self, JournalError> {
        let mut file = OpenOptions::new().create(true).read(true).append(true)
            .open(path).map_err(|e| JournalError::Io(e.to_string()))?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(|e| JournalError::Io(e.to_string()))?;

        let mut entries: Vec<Entry> = Vec::new();
        let mut prev = String::new();
        let mut valid_end: u64 = 0;
        let mut fence = 0u64;
        let mut pos = 0usize;
        while pos < buf.len() {
            let Some(nl) = buf[pos..].iter().position(|&b| b == b'\n') else { break };
            let line = &buf[pos..pos + nl];
            let e: Entry = serde_json::from_slice(line)
                .map_err(|_| JournalError::Corrupt(entries.len() as u64 + 1))?;
            let expect = e.clone().compute_hash();
            if e.hash != expect.hash || e.prev_hash != prev || e.seq != entries.len() as u64 + 1 {
                return Err(JournalError::Corrupt(e.seq)); // I11: jamás abrir sobre corrupción
            }
            prev = e.hash.clone();
            fence = fence.max(e.fence);
            entries.push(e);
            pos += nl + 1;
            valid_end = pos as u64;
        }
        let torn = (buf.len() as u64) - valid_end;
        if torn > 0 {
            // I12: prefijo válido conservado; cola parcial eliminada y señalizada.
            // Windows: an append-mode handle rejects set_len() with ERROR_ACCESS_DENIED,
            // so the truncation runs through a separate non-append read+write handle,
            // fsynced before the append handle is re-established (ack-after-durable).
            drop(file);
            let trunc = OpenOptions::new().read(true).write(true).open(path)
                .map_err(|e| JournalError::Io(e.to_string()))?;
            trunc.set_len(valid_end).map_err(|e| JournalError::Io(e.to_string()))?;
            trunc.sync_all().map_err(|e| JournalError::Io(e.to_string()))?;
            drop(trunc);
            file = OpenOptions::new().create(true).read(true).append(true).open(path)
                .map_err(|e| JournalError::Io(e.to_string()))?;
        }
        Ok(Self { file, entries, fence, torn_tail_bytes: torn })
    }

    pub fn append(&mut self, ts: u64, fence: u64, kind: &str, payload: Value)
        -> Result<Entry, JournalError>
    {
        if fence < self.fence {
            return Err(JournalError::StaleFence { given: fence, current: self.fence });
        }
        self.fence = fence;
        let e = Entry {
            seq: self.entries.len() as u64 + 1, ts, fence,
            kind: kind.into(), payload,
            prev_hash: self.entries.last().map(|x| x.hash.clone()).unwrap_or_default(),
            hash: String::new(),
        }.compute_hash();
        let mut line = serde_json::to_vec(&e).map_err(|x| JournalError::Io(x.to_string()))?;
        line.push(b'\n');
        self.file.write_all(&line).map_err(|x| JournalError::Io(x.to_string()))?;
        self.file.sync_all().map_err(|x| JournalError::Io(x.to_string()))?; // ack-after-durable
        self.entries.push(e.clone());
        Ok(e)
    }

    pub fn entries(&self) -> &[Entry] { &self.entries }
    pub fn head(&self) -> (u64, Option<String>) {
        (self.entries.len() as u64, self.entries.last().map(|e| e.hash.clone()))
    }
    pub fn fence(&self) -> u64 { self.fence }
}

/// Handle compartido para el gateway. `&mut` interno ⇒ un solo escritor por proceso;
/// el fence persistido rechaza escritores obsoletos entre reinicios (I13).
#[derive(Debug, Clone)]
pub struct SharedJournal(pub sync::Arc<sync::Mutex<FileJournal>>);

impl SharedJournal {
    pub fn new(j: FileJournal) -> Self { Self(sync::Arc::new(sync::Mutex::new(j))) }
    pub fn append(&self, ts: u64, fence: u64, kind: &str, payload: Value)
        -> Result<Entry, JournalError>
    {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).append(ts, fence, kind, payload)
    }
    pub fn snapshot(&self) -> Vec<Entry> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).entries().to_vec()
    }
}
