//! Durable execution runtime for the NEXUS-ZT gateway (self-hosted profile).
//!
//! A durable step is recorded in a transactional ledger before its side effects
//! run, so a crash and restart replay the committed result instead of running
//! the step twice. This crate provides:
//!
//! - [`DurableBackend`], an object-safe (`Box<dyn DurableBackend>`-compatible)
//!   trait for running one named durable step with a JSON payload and result;
//! - [`AgentscopeDurableBackend`], a self-hosted backend over
//!   `agentscope-durable` 0.3.0 and its SQLite store, wiring the real
//!   lease/fencing ledger (`admit -> begin -> finish`);
//! - [`DurableBackendError`], a typed error surface. No production path unwraps,
//!   expects, panics, or uses `unsafe`.
//!
//! There is deliberately no Lambda / AWS code path: this is the self-hosted
//! profile only.

mod backend;
mod error;
mod self_hosted;

pub use backend::{DurableBackend, StepFn, StepFuture};
pub use error::{DurableBackendError, DurableResult};
pub use self_hosted::AgentscopeDurableBackend;

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use serde_json::{json, Value};

    use super::*;

    fn ok_step(calls: Arc<AtomicUsize>, reply: Value) -> StepFn {
        Box::new(move |_payload: Value| {
            let reply = reply.clone();
            Box::pin(async move {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(reply)
            })
        })
    }

    #[tokio::test]
    async fn runs_a_step_and_commits_its_result() {
        let backend = AgentscopeDurableBackend::in_memory().expect("in-memory backend");
        let calls = Arc::new(AtomicUsize::new(0));

        let result = backend
            .run_step(
                "add",
                json!({ "a": 1, "b": 2 }),
                ok_step(calls.clone(), json!(3)),
            )
            .await
            .expect("step should run");

        assert_eq!(result, json!(3));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn replay_returns_committed_result_without_rerunning() {
        let backend = AgentscopeDurableBackend::in_memory().expect("in-memory backend");
        let calls = Arc::new(AtomicUsize::new(0));

        let first = backend
            .run_step("double", json!(21), ok_step(calls.clone(), json!(42)))
            .await
            .expect("first run");
        let second = backend
            .run_step("double", json!(21), ok_step(calls.clone(), json!(0)))
            .await
            .expect("replay");

        assert_eq!(first, json!(42));
        assert_eq!(second, json!(42), "replay returns the committed result");
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "the step body runs exactly once across replays"
        );
    }

    #[tokio::test]
    async fn a_failed_step_is_marked_unknown_and_surfaces_the_error() {
        let backend = AgentscopeDurableBackend::in_memory().expect("in-memory backend");
        let failing: StepFn = Box::new(|_payload: Value| {
            Box::pin(async move {
                Err(DurableBackendError::MissingResult {
                    name: "boom".into(),
                })
            })
        });

        let outcome = backend.run_step("boom", json!(null), failing).await;
        assert!(outcome.is_err());

        // A retry replays the unknown record's (absent) result path rather than
        // re-running the failed effect: it must not succeed with a fresh value.
        let replay: StepFn =
            Box::new(|_payload: Value| Box::pin(async move { Ok(json!("should not run")) }));
        let replayed = backend.run_step("boom", json!(null), replay).await;
        assert!(
            replayed.is_err(),
            "an unknown effect is never silently retried"
        );
    }

    #[tokio::test]
    async fn backend_is_object_safe() {
        let backend: Box<dyn DurableBackend> =
            Box::new(AgentscopeDurableBackend::in_memory().expect("in-memory backend"));
        let calls = Arc::new(AtomicUsize::new(0));

        let result = backend
            .run_step("boxed", json!(null), ok_step(calls.clone(), json!("ok")))
            .await
            .expect("boxed step should run");

        assert_eq!(result, json!("ok"));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn distinct_names_have_distinct_records() {
        let backend = AgentscopeDurableBackend::in_memory().expect("in-memory backend");
        let calls = Arc::new(AtomicUsize::new(0));

        let a = backend
            .run_step("alpha", json!(null), ok_step(calls.clone(), json!("A")))
            .await
            .expect("alpha");
        let b = backend
            .run_step("beta", json!(null), ok_step(calls.clone(), json!("B")))
            .await
            .expect("beta");

        assert_eq!(a, json!("A"));
        assert_eq!(b, json!("B"));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn same_name_with_different_payloads_are_distinct_steps() {
        // Regression: the ledger identity used to come from the step name alone,
        // so the second step below was answered with the first step's result.
        let backend = AgentscopeDurableBackend::in_memory().expect("in-memory backend");
        let calls = Arc::new(AtomicUsize::new(0));

        let first = backend
            .run_step(
                "v1/chat/completions",
                json!({ "prompt": "one" }),
                ok_step(calls.clone(), json!("first")),
            )
            .await
            .expect("first step");
        let second = backend
            .run_step(
                "v1/chat/completions",
                json!({ "prompt": "two" }),
                ok_step(calls.clone(), json!("second")),
            )
            .await
            .expect("second step");

        assert_eq!(first, json!("first"));
        assert_eq!(second, json!("second"));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "both step bodies run: neither is a replay of the other"
        );
    }

    #[tokio::test]
    async fn identity_is_not_confused_by_name_payload_boundaries() {
        let backend = AgentscopeDurableBackend::in_memory().expect("in-memory backend");
        let calls = Arc::new(AtomicUsize::new(0));

        let a = backend
            .run_step("ab", json!("c"), ok_step(calls.clone(), json!("A")))
            .await
            .expect("first");
        let b = backend
            .run_step("a", json!("bc"), ok_step(calls.clone(), json!("B")))
            .await
            .expect("second");

        assert_eq!(a, json!("A"));
        assert_eq!(b, json!("B"));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn open_creates_missing_parent_directories() {
        let root = std::env::temp_dir().join(format!(
            "nexus-durable-test-{}-{}",
            std::process::id(),
            "nested"
        ));
        let _ = std::fs::remove_dir_all(&root);
        let path = root.join("v5").join("deeper").join("durable.db");
        assert!(!path.parent().expect("has a parent").exists());

        let backend = AgentscopeDurableBackend::open(&path).expect("open should create the dirs");
        let calls = Arc::new(AtomicUsize::new(0));
        let result = backend
            .run_step("nested", json!(null), ok_step(calls.clone(), json!(1)))
            .await
            .expect("step on a freshly created store");
        assert_eq!(result, json!(1));
        assert!(path.exists(), "the database file was created");

        drop(backend);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn opens_a_file_backed_backend() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "nexus-durable-test-{}-{}.db",
            std::process::id(),
            "open"
        ));
        let _ = std::fs::remove_file(&path);

        let backend = AgentscopeDurableBackend::open(&path).expect("file backend");
        let calls = Arc::new(AtomicUsize::new(0));
        let result = backend
            .run_step("persist", json!(null), ok_step(calls.clone(), json!(7)))
            .await
            .expect("step on file backend");
        assert_eq!(result, json!(7));

        drop(backend);
        let _ = std::fs::remove_file(&path);
    }
}
