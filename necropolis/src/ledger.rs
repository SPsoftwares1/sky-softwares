use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const GENESIS: &str = "GENESIS";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub sequence: u64,
    pub timestamp: u64,
    pub kind: String,
    pub payload: Value,
    pub previous_hash: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verification {
    pub entries: u64,
    pub head_hash: String,
}

fn timestamp() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn digest(sequence: u64, timestamp: u64, kind: &str, payload: &Value, previous_hash: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sequence.to_le_bytes());
    hasher.update(timestamp.to_le_bytes());
    hasher.update((kind.len() as u64).to_le_bytes());
    hasher.update(kind.as_bytes());
    let encoded = serde_json::to_vec(payload).expect("JSON value serialization cannot fail");
    hasher.update((encoded.len() as u64).to_le_bytes());
    hasher.update(encoded);
    hasher.update(previous_hash.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn read_entries(path: &Path) -> io::Result<Vec<Entry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = File::open(path)?;
    let mut entries = Vec::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("blank ledger record at line {}", index + 1)));
        }
        let entry: Entry = serde_json::from_str(&line).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidData, format!("invalid ledger record at line {}: {error}", index + 1))
        })?;
        entries.push(entry);
    }
    Ok(entries)
}

pub fn verify(path: &Path) -> io::Result<Verification> {
    let entries = read_entries(path)?;
    let mut previous = GENESIS.to_owned();
    for (index, entry) in entries.iter().enumerate() {
        let expected_sequence = index as u64 + 1;
        if entry.sequence != expected_sequence {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("ledger sequence mismatch at record {expected_sequence}")));
        }
        if entry.previous_hash != previous {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("ledger chain mismatch at record {expected_sequence}")));
        }
        let expected_hash = digest(entry.sequence, entry.timestamp, &entry.kind, &entry.payload, &entry.previous_hash);
        if entry.hash != expected_hash {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("ledger hash mismatch at record {expected_sequence}")));
        }
        previous.clone_from(&entry.hash);
    }
    Ok(Verification { entries: entries.len() as u64, head_hash: previous })
}

pub fn append(path: &Path, kind: &str, payload: Value) -> io::Result<Entry> {
    if kind.trim().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "event kind cannot be empty"));
    }
    let state = verify(path)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut entry = Entry {
        sequence: state.entries + 1,
        timestamp: timestamp(),
        kind: kind.to_owned(),
        payload,
        previous_hash: state.head_hash,
        hash: String::new(),
    };
    entry.hash = digest(entry.sequence, entry.timestamp, &entry.kind, &entry.payload, &entry.previous_hash);
    let encoded = serde_json::to_vec(&entry).map_err(io::Error::other)?;
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(&encoded)?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    Ok(entry)
}

pub fn tail(path: &Path, count: usize) -> io::Result<Vec<Entry>> {
    verify(path)?;
    let entries = read_entries(path)?;
    Ok(entries.into_iter().rev().take(count).collect::<Vec<_>>().into_iter().rev().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_path(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("dk-graveglass-{}-{label}.jsonl", std::process::id()))
    }

    #[test]
    fn appends_and_verifies_a_hash_chain() {
        let path = test_path("chain");
        let _ = fs::remove_file(&path);
        append(&path, "mission.created", serde_json::json!({"id": 7})).unwrap();
        append(&path, "mission.completed", serde_json::json!({"id": 7})).unwrap();
        let result = verify(&path).unwrap();
        assert_eq!(result.entries, 2);
        assert_ne!(result.head_hash, GENESIS);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn detects_payload_tampering() {
        let path = test_path("tamper");
        let _ = fs::remove_file(&path);
        append(&path, "model.response", serde_json::json!({"digest": "original"})).unwrap();
        let mut entries = read_entries(&path).unwrap();
        entries[0].payload = serde_json::json!({"digest": "altered"});
        fs::write(&path, format!("{}\n", serde_json::to_string(&entries[0]).unwrap())).unwrap();
        assert_eq!(verify(&path).unwrap_err().kind(), io::ErrorKind::InvalidData);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_broken_sequence_and_empty_event_kind() {
        let path = test_path("sequence");
        let _ = fs::remove_file(&path);
        assert_eq!(append(&path, "  ", Value::Null).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        append(&path, "event", Value::Null).unwrap();
        let mut entries = read_entries(&path).unwrap();
        entries[0].sequence = 9;
        fs::write(&path, format!("{}\n", serde_json::to_string(&entries[0]).unwrap())).unwrap();
        assert_eq!(verify(&path).unwrap_err().kind(), io::ErrorKind::InvalidData);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn tail_refuses_to_display_tampered_history() {
        let path = test_path("tail-tamper");
        let _ = fs::remove_file(&path);
        append(&path, "event", serde_json::json!({"id": 1})).unwrap();
        let mut entries = read_entries(&path).unwrap();
        entries[0].kind = "rewritten.event".into();
        fs::write(&path, format!("{}\\n", serde_json::to_string(&entries[0]).unwrap())).unwrap();
        assert_eq!(tail(&path, 10).unwrap_err().kind(), io::ErrorKind::InvalidData);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn tail_returns_newest_records_in_chronological_order() {
        let path = test_path("tail");
        let _ = fs::remove_file(&path);
        for id in 1..=4 {
            append(&path, "event", serde_json::json!({"id": id})).unwrap();
        }
        let recent = tail(&path, 2).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].sequence, 3);
        assert_eq!(recent[1].sequence, 4);
        fs::remove_file(path).unwrap();
    }
}