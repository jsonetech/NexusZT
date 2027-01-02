//! HTTP de ceremonias. axum/tokio viven AQUÍ, nunca en nx-mandate.
//! Rutas: registration (scope mandate.register) y signing (scope mandate.sign).
// [DEV-3C-3] Staging had no `fn main()`; added the minimal tokio entrypoint so
// the crate is a runnable bin. Handlers stay `unimplemented!` (WIRE-10/11).
#[tokio::main]
async fn main() {
    let app = App(std::sync::Arc::new(std::sync::Mutex::new(unconfigured_service())));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, router(app)).await.unwrap();
}

fn unconfigured_service() -> nx_mandate::service::Service {
    unimplemented!("WIRE-11: construir Service desde config/custodia")
}
use axum::{extract::State, routing::post, Json, Router};
use std::sync::{Arc, Mutex};

#[derive(Clone)] struct App(Arc<Mutex<nx_mandate::service::Service>>);

pub fn router(app: App) -> Router {
    Router::new()
        .route("/v1/mandates/ceremonies", post(create_ceremony))   // → challenge + shown_context
        .route("/v1/mandates/ceremonies/{id}/assert", post(assert_and_mint))
        .route("/v1/mandates/{id}/revoke", post(revoke))           // seal mandate_revoked
        .route("/v1/credentials/register/options", post(reg_options))
        .route("/v1/credentials/register/verify", post(reg_verify))
        .with_state(app)
}

// [H] handlers: JSON estricto (DisallowUnknownFields equivalente), cuotas
// separadas UI/máquina (patrón Fabric), errores con Code+exit+remediation.
// El scope se resuelve del token/mTLS, NUNCA del body (W6 de ADR-0002).
async fn create_ceremony(State(_a): State<App>, Json(_b): Json<serde_json::Value>)
    -> Json<serde_json::Value> { unimplemented!("WIRE-11: options + nonce + ttl") }
async fn assert_and_mint(State(_a): State<App>, Json(_b): Json<serde_json::Value>)
    -> Json<serde_json::Value> { unimplemented!("WIRE-11: Service::mint") }
async fn revoke(State(_a): State<App>, Json(_b): Json<serde_json::Value>)
    -> Json<serde_json::Value> { unimplemented!("WIRE-11: seal mandate_revoked") }
async fn reg_options(State(_a): State<App>, Json(_b): Json<serde_json::Value>)
    -> Json<serde_json::Value> { unimplemented!("WIRE-10") }
async fn reg_verify(State(_a): State<App>, Json(_b): Json<serde_json::Value>)
    -> Json<serde_json::Value> { unimplemented!("WIRE-10") }
