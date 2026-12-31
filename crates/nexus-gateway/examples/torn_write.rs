//! Export survives an interrupted last write and refuses a corrupt line elsewhere.
use nexus_gateway::{bundle, routes::receipts::append_attestation};
use std::path::{Path, PathBuf};
fn seal(dir: &Path, i: u32) -> serde_json::Value {
    append_attestation(
        dir,
        7,
        &serde_json::json!({"schemaId":"t.v1","i":i,"s":"ñ€"}),
    )
    .unwrap()
}
fn log_of(dir: &Path) -> PathBuf {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .unwrap()
}
fn export(log: &Path) -> Result<u64, String> {
    bundle::export_bundle(log, "t", &bundle::ReceiptSelection::Index(0), None)
        .map(|e| e.tree_size)
        .map_err(|e| e.to_string())
}
fn main() {
    let root = std::env::temp_dir().join(format!("nx-torn-{}", std::process::id()));
    let src = root.join("src");
    std::fs::create_dir_all(&src).unwrap();
    seal(&src, 1);
    seal(&src, 2);
    let log = log_of(&src);
    let full = std::fs::read(&log).unwrap();
    let first_len = full.iter().position(|&b| b == b'\n').unwrap() + 1;
    let second = &full[first_len..full.len() - 1];
    // Restart after a cut at every byte of the second record.
    for at in 1..second.len() {
        let dir = root.join(format!("c{at}"));
        std::fs::create_dir_all(&dir).unwrap();
        for entry in std::fs::read_dir(&src).unwrap() {
            let p = entry.unwrap().path();
            let name = p.file_name().unwrap().to_str().unwrap().to_owned();
            if p.is_file()
                && !name.contains("ledger")
                && !name.contains(".db")
                && !name.contains("sqlite")
            {
                std::fs::copy(&p, dir.join(name)).unwrap();
            }
        }
        let l = log_of(&dir);
        std::fs::write(&l, &full[..first_len + at]).unwrap();
        assert_eq!(export(&l), Ok(1), "export before repair, cut {at}");
        let r = seal(&dir, 3);
        assert_eq!(
            (r["leafIndex"].as_u64(), r["treeSize"].as_u64()),
            (Some(1), Some(2)),
            "cut {at}: {r}"
        );
        assert_eq!(export(&l), Ok(2), "export after repair, cut {at}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
    println!("cuts checked: {}", second.len() - 1);
    // A corrupt line that is not an interrupted last write stops the export.
    let mut bad = full[..first_len].to_vec();
    bad.extend_from_slice(b"{\"receipt\"\n");
    bad.extend_from_slice(&full[first_len..]);
    std::fs::write(&log, &bad).unwrap();
    println!("middle: {:?}", export(&log));
    let mut bad = full.clone();
    bad.extend_from_slice(b"garbage\n");
    std::fs::write(&log, &bad).unwrap();
    println!("terminated last line: {:?}", export(&log));
    std::fs::remove_dir_all(&root).unwrap();
}
