//! NEXUS-ZT gateway binary.

use anyhow::Result;
use nexus_core::config::Config;
use nexus_gateway::{build_router, AppState};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let config_path =
        std::env::var("NEXUS_ZT_CONFIG").unwrap_or_else(|_| "config/nexus-zt.toml".to_owned());
    let config = Config::load(&config_path)?;
    let state = AppState::new(config);

    let addr = format!(
        "{}:{}",
        state.config.gateway.host, state.config.gateway.port
    );
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "gateway listening");

    axum::serve(listener, build_router(state)).await?;
    Ok(())
}
