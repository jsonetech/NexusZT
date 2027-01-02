//! Gate: RUSTFLAGS="--cfg loom" cargo test -p nx-effects --test loom_fencing --release
#![cfg(loom)]
use loom::{model, thread};
use nx_effects::journal::{FileJournal, SharedJournal};
use serde_json::json;

#[test]
fn i13_single_successful_writer_per_fence_race() {
    model(|| {
        let d = tempfile::tempdir().unwrap();
        let j = SharedJournal::new(FileJournal::open(&d.path().join("j.jsonl")).unwrap());
        j.append(1, 5, "epoch", json!({})).unwrap(); // fence actual = 5
        let (j1, j2) = (j.clone(), j.clone());
        let t1 = thread::spawn(move || j1.append(2, 4, "stale", json!({})).is_ok());
        let t2 = thread::spawn(move || j2.append(2, 4, "stale", json!({})).is_ok());
        // Ningún escritor con fence obsoleto tiene éxito, bajo cualquier interleaving.
        assert!(!t1.join().unwrap());
        assert!(!t2.join().unwrap());
    });
}
