//! Object-safe durable backend abstraction.
//!
//! The v5 roadmap declares `DurableBackend::run_step` with a generic
//! `async fn` and a caller-supplied closure, which is not dyn compatible: a
//! `Box<dyn DurableBackend>` cannot be formed from a method that is generic
//! over the step function. This module keeps the same intent — run one named
//! durable step and return its JSON result — while staying object-safe:
//!
//! - the step body is passed as a boxed, `'static` closure returning a boxed
//!   future ([`StepFn`]), not as a generic parameter;
//! - the payload and result are concrete [`serde_json::Value`]s, so the method
//!   has no type parameters at all;
//! - [`DurableBackend`] is therefore dyn compatible and `Box<dyn
//!   DurableBackend>` compiles.

use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;
use serde_json::Value;

use crate::error::DurableResult;

/// A boxed, sendable future produced by a durable step body.
pub type StepFuture = Pin<Box<dyn Future<Output = DurableResult<Value>> + Send + 'static>>;

/// A boxed, `'static`, sendable step body.
///
/// The closure receives the step payload and resolves to the step result. It is
/// boxed rather than generic so that [`DurableBackend::run_step`] has no type
/// parameters and the trait stays object-safe.
pub type StepFn = Box<dyn FnOnce(Value) -> StepFuture + Send + 'static>;

/// A durable execution backend.
///
/// Implementations persist a step's identity and result so that a crash and
/// restart can replay the step from its committed record instead of running its
/// side effects twice. The lease/fencing semantics are owned by the concrete
/// backend; callers only see "run this named step with this payload".
#[async_trait]
pub trait DurableBackend: Send + Sync {
    /// Run the durable step named `name` with `payload`.
    ///
    /// The backend admits the step into its durable ledger, acquires the write
    /// lease (its fencing token) for that step, runs `step`, and commits the
    /// result. A replay of an already-committed step returns the committed
    /// result without invoking `step` again.
    async fn run_step(&self, name: &str, payload: Value, step: StepFn) -> DurableResult<Value>;
}
