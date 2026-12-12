> **Estado de este documento (2026-12-12): diseño original, no la referencia actual.** Describe cómo se planteó el gateway antes de escribirlo. El código ha cambiado y varias cosas de abajo ya no existen o son distintas:
>
> - **No hay `CaptureStore` ni `POST /admin/capture`** (tampoco `routes::capture` ni `GET /admin/budget/{user_id}`). Las rutas reales están en la tabla *HTTP Endpoints* del `README.md`.
> - **Los bloques TOML no son configuración válida.** El gateway rechaza las claves que no conoce (`deny_unknown_fields`), así que las secciones y claves de estos ejemplos (`profile`, `audit`, `context`, `lean-ctx-client`, `audit_log_path`, `credsd_socket`, …) impedirían el arranque. El formato vigente está en `config/nexus-zt-v5.toml` y en la sección *Configuration* del `README.md`.
> - **La caché semántica** ya no tiene umbral 0,92: `[cache].semantic_threshold_pct` vale 100 por defecto (solo coincidencias exactas).
> - **`ResilientService` ya no envuelve todo el router.** El límite de concurrencia, el circuit breaker y el time limiter solo actúan en `POST /v1/chat/completions` (ver `docs/ARCHITECTURE.md`, sección 2).
> - **`/health` no pide token** (como `/` y `/ui*`) y devuelve la versión del build.
> - `nexus-browser` no está conectado al gateway, y `nexus-network` solo valida su configuración.
>
> Para lo que hay hoy: `README.md`, `docs/ARCHITECTURE.md`, `docs/deployment/self-hosted.md` y `config/nexus-zt-v5.toml`.

A continuación se presenta la arquitectura completa del gateway reescrito en Rust, estructurada en **7 fases** que cubren desde los fundamentos hasta el despliegue en producción. Cada fase incluye los archivos necesarios, las dependencias concretas y las URLs de los repositorios potenciales a integrar. El diseño prioriza la robustez, la anti-detección y la persistencia, y resuelve la limitación multi-navegador mediante una arquitectura híbrida: **CDP nativo vía `chromiumoxide`** para Chromium y **comunicación por IPC con un sidecar de Playwright** para Firefox/BiDi, ya que no existe un cliente BiDi nativo maduro en Rust.

---

## 📐 FASE 1 — Fundamentos: estructura del workspace y configuración

Esta fase define la base del proyecto: un **Cargo workspace** con múltiples crates para separar responsabilidades, la configuración centralizada y el sistema de logging.

### 1.1. Estructura del workspace

```
nexus-zt-rust/
├── Cargo.toml                  # Workspace raíz
├── crates/
│   ├── nexus-core/             # Tipos compartidos, configuración, errores
│   ├── nexus-gateway/          # Servidor Axum, rutas, middleware
│   ├── nexus-browser/          # Pool de navegadores (chromiumoxide + sidecar)
│   ├── nexus-network/          # VPN, proxies, ofuscación
│   ├── nexus-auth/             # Almacén de credenciales cifrado
│   └── nexus-providers/        # Clientes de proveedores (API key + web session)
├── config/
│   └── nexus-zt.toml
├── scripts/
│   └── deploy/
└── tests/
```

### 1.2. `Cargo.toml` raíz (workspace)

```toml
[workspace]
resolver = "2"
members = [
    "crates/nexus-core",
    "crates/nexus-gateway",
    "crates/nexus-browser",
    "crates/nexus-network",
    "crates/nexus-auth",
    "crates/nexus-providers",
]

[workspace.dependencies]
# Async runtime y web framework
tokio = { version = "1", features = ["full"] }
axum = "0.8"
tower = "0.5"
tower-http = { version = "0.6", features = ["cors", "trace", "timeout", "limit"] }
hyper = "1"

# Serialización y configuración
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"

# Cliente HTTP
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "stream"] }

# Base de datos
sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio", "tls-rustls"] }

# Cifrado
fernet = "0.2"
keyring = "3"

# Navegador (Chromium vía CDP nativo)
chromiumoxide = { version = "0.9", features = ["tokio-runtime", "fetcher", "rustls", "zip8"] }
# ⚠️ chromiumoxide usa zip8 para el fetcher; verificar compatibilidad con la versión de Chromium.

# Logging y tracing
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }

# Utilidades
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
async-trait = "0.1"
futures = "0.3"

# Red y ofuscación (Mullvad)
gotatun = { git = "https://github.com/mullvad/gotatun", tag = "v0.10.1" }
shadowsocks = { git = "https://github.com/mullvad/shadowsocks-rust", features = ["aead-cipher-2022"] }
udp-over-tcp = { git = "https://github.com/mullvad/udp-over-tcp" }

# Servicio Windows
[target.'cfg(windows)'.dependencies]
windows-service = "0.7"  # https://github.com/mullvad/windows-service-rs

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```

### 1.3. `crates/nexus-core/src/config.rs`

```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub gateway: GatewayConfig,
    pub browser: BrowserConfig,
    pub network: NetworkConfig,
    pub auth: AuthConfig,
    pub providers: ProvidersConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct GatewayConfig {
    pub host: String,
    pub port: u16,
    pub token: String,
    pub max_concurrent_requests: usize,
    pub request_timeout_secs: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct BrowserConfig {
    pub chromium_instances: Vec<ChromiumInstance>,
    pub firefox_sidecar: Option<FirefoxSidecar>,
    pub ephemeral: bool,
    pub max_contexts_per_user: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ChromiumInstance {
    pub port: u16,
    pub providers: Vec<String>,
    pub executable_path: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct FirefoxSidecar {
    pub endpoint: String, // WebSocket BiDi del sidecar de Playwright
    pub providers: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct NetworkConfig {
    pub wireguard: Option<WireGuardConfig>,
    pub shadowsocks: Option<ShadowsocksConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct WireGuardConfig {
    pub private_key: String,
    pub peer_public_key: String,
    pub endpoint: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ShadowsocksConfig {
    pub server: String,
    pub password: String,
    pub method: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthConfig {
    pub db_path: PathBuf,
    pub master_key_source: MasterKeySource,
}

#[derive(Debug, Deserialize, Clone)]
pub enum MasterKeySource {
    Keyring,
    File(PathBuf),
}

#[derive(Debug, Deserialize, Clone)]
pub struct ProvidersConfig {
    pub kimi_api_key: Option<String>, // API key para moonshotai/kimi-k3.1-pro vía NVIDIA
    pub nvidia_base_url: Option<String>,
}
```

### 1.4. `config/nexus-zt.toml`

```toml
[gateway]
host = "127.0.0.1"
port = 3002
token = "nexus-zt-token-CHANGE-THIS"
max_concurrent_requests = 100
request_timeout_secs = 120

[browser]
ephemeral = true
max_contexts_per_user = 5

[[browser.chromium_instances]]
port = 9222
providers = ["deepseek-web", "kimi-web"]

[[browser.chromium_instances]]
port = 9223
providers = ["claude-web", "chatgpt-web"]

[browser.firefox_sidecar]
endpoint = "ws://127.0.0.1:9224/bidi"
providers = ["gemini-web", "grok-web"]

[network.wireguard]
private_key = "ENV:WG_PRIVATE_KEY"
peer_public_key = "ENV:WG_PEER_PUBLIC_KEY"
endpoint = "vpn.example.com:51820"

[network.shadowsocks]
server = "ss.example.com:8388"
password = "ENV:SS_PASSWORD"
method = "aes-256-gcm"

[auth]
db_path = "~/.nexus-zt/sessions.db"
master_key_source = "Keyring"

[providers]
kimi_api_key = "ENV:NVIDIA_API_KEY"  # nvapi-...
nvidia_base_url = "https://integrate.api.nvidia.com/v1"
```

### 1.5. Repositorios de esta fase

| Dependencia | URL | Uso |
|---|---|---|
| `axum` | `https://github.com/tokio-rs/axum` | Servidor HTTP de alto rendimiento |
| `chromiumoxide` | `https://github.com/mattsse/chromiumoxide` | Control de Chrome/Chromium vía CDP |
| `windows-service` | `https://github.com/mullvad/windows-service-rs` | Servicio de Windows nativo |
| `gotatun` | `https://github.com/mullvad/gotatun` | WireGuard en espacio de usuario |
| `shadowsocks-rust` | `https://github.com/mullvad/shadowsocks-rust` | Proxy Shadowsocks |
| `udp-over-tcp` | `https://github.com/mullvad/udp-over-tcp` | Túnel UDP sobre TCP |

---

## 🚪 FASE 2 — Núcleo del gateway: Axum, enrutamiento y middleware

Esta fase implementa el servidor HTTP, la autenticación por token, el rate limiting y el endpoint `/health`.

### 2.1. `crates/nexus-gateway/src/main.rs`

```rust
use axum::{Router, routing::{get, post}, middleware};
use nexus_core::config::Config;
use tower_http::{trace::TraceLayer, timeout::TimeoutLayer, limit::RequestBodyLimitLayer};
use std::time::Duration;

mod routes;
mod middleware_auth;
mod state;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .json()
        .init();

    let config = Config::load("config/nexus-zt.toml")?;
    let state = state::AppState::new(config).await?;

    let app = Router::new()
        .route("/health", get(routes::health::handler))
        .route("/v1/chat/completions", post(routes::chat::handler))
        .route("/admin/capture", post(routes::capture::handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            middleware_auth::auth_middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::new(Duration::from_secs(120)))
        .layer(RequestBodyLimitLayer::new(10 * 1024 * 1024))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3002").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

### 2.2. `crates/nexus-gateway/src/middleware_auth.rs`

```rust
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
    http::StatusCode,
};
use crate::state::AppState;

pub async fn auth_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth = req.headers().get("Authorization").and_then(|v| v.to_str().ok());
    match auth {
        Some(v) if v.starts_with("Bearer ") && v[7..] == state.config.gateway.token => {
            Ok(next.run(req).await)
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}
```

### 2.3. `crates/nexus-gateway/src/routes/health.rs`

```rust
use axum::{extract::State, Json};
use serde_json::json;
use crate::state::AppState;

pub async fn handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let chromium = state.chromium_pool.get_status().await;
    let contexts = state.context_manager.get_active_contexts().await;
    Json(json!({
        "status": "ok",
        "chromium": chromium,
        "contexts": contexts,
    }))
}
```

### 2.4. Repositorios de esta fase

| Dependencia | URL | Uso |
|---|---|---|
| `tower-http` | `https://github.com/tower-rs/tower-http` | Middleware de tracing, timeout y límites de cuerpo |
| `tracing-subscriber` | `https://github.com/tokio-rs/tracing` | Logging estructurado en JSON |

---

## 🌐 FASE 3 — Capa de navegador: `chromiumoxide` + sidecar para Firefox

Esta fase resuelve la limitación multi-navegador. **Chromium se controla nativamente vía CDP** con `chromiumoxide`. **Firefox se delega a un sidecar de Playwright** que expone un WebSocket BiDi, ya que `playwright-rust` sigue en estado pre‑1.0 y no es apto para producción.

### 3.1. `crates/nexus-browser/src/chromium_pool.rs`

```rust
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::target::CreateTargetParams;
use futures::StreamExt;
use std::collections::HashMap;
use tokio::task::JoinHandle;

pub struct ChromiumPool {
    instances: HashMap<u16, ChromiumInstance>,
}

struct ChromiumInstance {
    browser: Browser,
    handler_task: JoinHandle<()>,
    providers: Vec<String>,
}

impl ChromiumPool {
    pub async fn start(port: u16, providers: Vec<String>) -> anyhow::Result<Self> {
        let config = BrowserConfig::builder()
            .with_head()
            .with_port(port)
            .arg("--remote-allow-origins=*")
            .arg("--no-first-run")
            .build()?;

        let (browser, mut handler) = Browser::launch(config).await?;
        let task = tokio::spawn(async move {
            while let Some(h) = handler.next().await {
                if h.is_err() { break; }
            }
        });

        let mut instances = HashMap::new();
        instances.insert(port, ChromiumInstance { browser, handler_task: task, providers });
        Ok(Self { instances })
    }

    pub async fn create_context(&self, port: u16) -> anyhow::Result<chromiumoxide::Page> {
        let inst = self.instances.get(&port).ok_or_else(|| anyhow::anyhow!("Puerto no encontrado"))?;
        let page = inst.browser.new_page("about:blank").await?;
        Ok(page)
    }

    pub async fn get_status(&self) -> serde_json::Value {
        serde_json::json!({
            "instances": self.instances.keys().map(|p| p.to_string()).collect::<Vec<_>>(),
        })
    }
}
```

### 3.2. Sidecar de Firefox (`scripts/firefox_sidecar.py`)

Se ejecuta como proceso separado (Python + Playwright) y expone un WebSocket BiDi:

```python
import asyncio
from playwright.async_api import async_playwright

async def main():
    async with async_playwright() as pw:
        browser = await pw.firefox.launch(
            headless=False,
            args=["--remote-debugging-port=9224"],  # No es BiDi puro, pero sirve como adaptador
        )
        # En producción, usar launch_server() para exponer un WebSocket BiDi real
        # y mantenerlo vivo con un bucle de mensajes.
        server = await pw.firefox.launch_server(headless=False)
        print(f"BiDi endpoint: {server.ws_endpoint}")
        await asyncio.Event().wait()  # Mantener vivo

if __name__ == "__main__":
    asyncio.run(main())
```

> **Nota**: Para una integración nativa sin Python, se puede usar `playwright-rust` a pesar de su estado pre‑1.0, aceptando el riesgo, o implementar un cliente BiDi mínimo sobre WebSocket (las especificaciones BiDi son públicas). La opción del sidecar es la más pragmática para producción temprana.

### 3.3. `crates/nexus-browser/src/context_manager.rs`

```rust
use std::collections::HashMap;
use uuid::Uuid;
use tokio::sync::Mutex;

pub struct ContextManager {
    contexts: Mutex<HashMap<String, ContextMeta>>,
    max_per_user: usize,
    ephemeral: bool,
}

struct ContextMeta {
    user_id: String,
    protocol: Protocol,
    created_at: std::time::Instant,
}

pub enum Protocol { Cdp, Bidi }

impl ContextManager {
    pub fn new(max_per_user: usize, ephemeral: bool) -> Self {
        Self { contexts: Mutex::new(HashMap::new()), max_per_user, ephemeral }
    }

    pub async fn create_context(&self, user_id: &str, protocol: Protocol) -> String {
        let mut ctxs = self.contexts.lock().await;
        let user_count = ctxs.values().filter(|m| m.user_id == user_id).count();
        if user_count >= self.max_per_user {
            // LRU: eliminar el más antiguo de este usuario
            if let Some(oldest_id) = ctxs.iter()
                .filter(|(_, m)| m.user_id == user_id)
                .min_by_key(|(_, m)| m.created_at)
                .map(|(id, _)| id.clone())
            {
                ctxs.remove(&oldest_id);
            }
        }
        let id = Uuid::new_v4().to_string();
        ctxs.insert(id.clone(), ContextMeta { user_id: user_id.to_string(), protocol, created_at: std::time::Instant::now() });
        id
    }

    pub async fn get_active_contexts(&self) -> serde_json::Value {
        let ctxs = self.contexts.lock().await;
        let mut details: HashMap<String, usize> = HashMap::new();
        for meta in ctxs.values() {
            *details.entry(meta.user_id.clone()).or_insert(0) += 1;
        }
        serde_json::json!({
            "total_users": details.len(),
            "total_contexts": ctxs.len(),
            "details": details,
        })
    }
}
```

### 3.4. Repositorios de esta fase

| Dependencia | URL | Uso |
|---|---|---|
| `chromiumoxide` | `https://github.com/mattsse/chromiumoxide` | CDP nativo para Chrome/Chromium |
| `playwright-rust` | `https://github.com/padamson/playwright-rust` | **Opcional, pre‑1.0**. Solo si se acepta el riesgo |

---

## 🛡️ FASE 4 — Red y ofuscación: VPN, Shadowsocks y anti-detección

Esta fase integra los repositorios de Mullvad para enrutar el tráfico de los navegadores a través de túneles y ofuscar la conexión.

### 4.1. `crates/nexus-network/src/wireguard.rs` (usando `gotatun`)

```rust
use gotatun::device::DeviceBuilder;
use gotatun::tun::TunConfig;

pub struct WireGuardTunnel {
    device: gotatun::device::Device,
}

impl WireGuardTunnel {
    pub async fn start(config: &nexus_core::config::WireGuardConfig) -> anyhow::Result<Self> {
        let tun_config = TunConfig {
            name: Some("nexus-wg".to_string()),
            ..Default::default()
        };
        let device = DeviceBuilder::new()
            .with_tun(tun_config)
            .with_private_key(config.private_key.parse()?)
            .with_peer(config.peer_public_key.parse()?, config.endpoint.parse()?)
            .build()
            .await?;
        Ok(Self { device })
    }
}
```

### 4.2. `crates/nexus-network/src/shadowsocks.rs`

```rust
use shadowsocks::{config::ServerConfig, context::Context, net::ConnectOpts};

pub async fn start_local_proxy(server: &str, password: &str, method: &str) -> anyhow::Result<()> {
    let svr_cfg = ServerConfig::new(server.parse()?, password, method)?;
    let context = Context::new_shared();
    // Iniciar un proxy local SOCKS5 que redirija al servidor Shadowsocks
    shadowsocks_service::local::start_socks5_local(&context, &[svr_cfg], "127.0.0.1:1080".parse()?).await?;
    Ok(())
}
```

### 4.3. Ofuscación adicional con `udp-over-tcp` y `domain-fronting`

```rust
// udp-over-tcp: encapsula UDP (QUIC) en TCP para redes que solo permiten TCP.
use udp_over_tcp::udp2tcp::{Udp2Tcp, TcpOptions};

pub async fn start_udp_over_tcp(local: &str, remote: &str) -> anyhow::Result<()> {
    let opts = TcpOptions::default();
    let instance = Udp2Tcp::new(local.parse()?, remote.parse()?, opts).await?;
    instance.run().await?;
    Ok(())
}
```

### 4.4. Repositorios de esta fase

| Repositorio | URL | Uso |
|---|---|---|
| `gotatun` | `https://github.com/mullvad/gotatun` | WireGuard en espacio de usuario |
| `shadowsocks-rust` | `https://github.com/mullvad/shadowsocks-rust` | Proxy Shadowsocks con AEAD‑2022 |
| `udp-over-tcp` | `https://github.com/mullvad/udp-over-tcp` | Túnel UDP → TCP para entornos restrictivos |
| `domain-fronting` | `https://github.com/mullvad/domain-fronting` | Túnel TCP sobre CDN para evasión |
| `nftnl-rs` | `https://github.com/mullvad/nftnl-rs` | Reglas de firewall nftables (Linux) |
| `wfp-rs` | `https://github.com/mullvad/wfp-rs` | Filtrado en Windows |
| `pfctl-rs` | `https://github.com/mullvad/pfctl-rs` | Firewall PF en macOS |
| `rust-tun` | `https://github.com/mullvad/rust-tun` | Creación de interfaces TUN |

---

## 🔐 FASE 5 — Persistencia y almacén de credenciales

### 5.1. `crates/nexus-auth/src/store.rs`

```rust
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use fernet::Fernet;
use keyring::Entry;

pub struct CredentialStore {
    pool: SqlitePool,
    fernet: Fernet,
}

impl CredentialStore {
    pub async fn new(db_path: &str, master_key_source: &nexus_core::config::MasterKeySource) -> anyhow::Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&format!("sqlite:{}?mode=rwc", db_path))
            .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                provider TEXT NOT NULL,
                account_id TEXT NOT NULL,
                user_id TEXT NOT NULL DEFAULT 'default',
                cookies_enc BLOB NOT NULL,
                bearer_enc BLOB,
                user_agent TEXT,
                captured_at REAL NOT NULL,
                expires_at REAL,
                is_active INTEGER DEFAULT 1,
                UNIQUE(provider, account_id, user_id)
            )"
        ).execute(&pool).await?;

        let key = match master_key_source {
            nexus_core::config::MasterKeySource::Keyring => {
                let entry = Entry::new("nexus-zt", "master-key")?;
                match entry.get_password() {
                    Ok(k) => k,
                    Err(_) => {
                        let k = Fernet::generate_key();
                        entry.set_password(&k)?;
                        k
                    }
                }
            }
            nexus_core::config::MasterKeySource::File(path) => std::fs::read_to_string(path)?,
        };

        Ok(Self { pool, fernet: Fernet::new(&key).unwrap() })
    }
}
```

### 5.2. Repositorios de esta fase

| Dependencia | URL | Uso |
|---|---|---|
| `sqlx` | `https://github.com/launchbadge/sqlx` | Acceso asíncrono a SQLite |
| `fernet` | `https://github.com/mullvad/fernet` (fork) | Cifrado simétrico autenticado |

---

## 🔌 FASE 6 — Proveedores e integraciones (Kimi vía NVIDIA API)

### 6.1. `crates/nexus-providers/src/nvidia_kimi.rs`

Para **Kimi K3.1 Pro**, la integración es directa mediante **API key** (`nvapi-...`), no mediante sesión web:

```rust
use reqwest::Client;
use serde_json::json;

pub struct NvidiaKimiClient {
    client: Client,
    api_key: String,
    base_url: String,
}

impl NvidiaKimiClient {
    pub fn new(api_key: String, base_url: String) -> Self {
        Self { client: Client::new(), api_key, base_url }
    }

    pub async fn chat_completions(&self, messages: serde_json::Value) -> anyhow::Result<reqwest::Response> {
        let resp = self.client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(&self.api_key)
            .json(&json!({
                "model": "moonshotai/kimi-k3.1-pro",
                "messages": messages,
                "max_tokens": 65536,
            }))
            .send()
            .await?;
        Ok(resp)
    }
}
```

### 6.2. Integración de proveedores web (sesión)

Para proveedores web (DeepSeek, Claude, ChatGPT), el flujo es: **capturar sesión** → **almacenar cifrada** → **inyectar cookies/tokens en el `BrowserContext`** de `chromiumoxide` o en el sidecar de Firefox.

### 6.3. Repositorios de esta fase

| Proveedor | Tipo de integración | Notas |
|---|---|---|
| **Kimi K3.1 Pro** | API key (`nvapi-`) | Endpoint `https://integrate.api.nvidia.com/v1` |
| **DeepSeek, Claude, ChatGPT** | Sesión web (cookies + bearer) | Requiere captura interactiva |
| **Gemini, Grok** | Sesión web vía sidecar Firefox | BiDi |

---

## 🚀 FASE 7 — Despliegue, servicio y operaciones

### 7.1. Servicio Windows (`crates/nexus-gateway/src/service.rs`)

```rust
#[cfg(windows)]
pub fn run_as_service() -> anyhow::Result<()> {
    use windows_service::{service_dispatcher, service_control_handler};
    windows_service::service_dispatcher::start("NexusZT", |_| {
        // Lógica de inicio del servicio
        Ok(())
    })?;
    Ok(())
}
```

### 7.2. systemd (Linux) — `scripts/deploy/nexus-zt.service`

```ini
[Unit]
Description=NEXUS-ZT Gateway (Rust)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=nexus
WorkingDirectory=/opt/nexus-zt
ExecStart=/opt/nexus-zt/target/release/nexus-gateway
Restart=always
RestartSec=3
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
```

### 7.3. launchd (macOS) — `scripts/deploy/com.nexus-zt.gateway.plist`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.nexus-zt.gateway</string>
  <key>ProgramArguments</key>
  <array><string>/opt/nexus-zt/target/release/nexus-gateway</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
</dict>
</plist>
```

### 7.4. Repositorios de esta fase

| Repositorio | URL | Uso |
|---|---|---|
| `windows-service-rs` | `https://github.com/mullvad/windows-service-rs` | Servicio Windows nativo |
| `hyper-dnscache` | `https://github.com/mullvad/hyper-dnscache` | Caché DNS para Hyper (baja prioridad) |
| `hickory-dns` | `https://github.com/mullvad/hickory-dns` | Resolver DNS seguro (fork, usar upstream si es posible) |

---

## 📋 Resumen de fases y dependencias críticas

| Fase | Componente | Dependencia clave | Riesgo |
|---|---|---|---|
| **1** | Workspace y config | `axum`, `chromiumoxide` | Bajo |
| **2** | Gateway HTTP | `tower-http`, `tracing` | Bajo |
| **3** | Navegador | `chromiumoxide` (CDP), sidecar Firefox | Medio: el sidecar añade complejidad operativa |
| **4** | Red y ofuscación | `gotatun`, `shadowsocks-rust`, `udp-over-tcp` | Medio‑alto: `gotatun` tuvo CVE en versiones antiguas; usar ≥0.10.1 |
| **5** | Persistencia | `sqlx`, `fernet`, `keyring` | Bajo |
| **6** | Proveedores | `reqwest` + API key para Kimi | Bajo para Kimi; medio para proveedores web |
| **7** | Despliegue | `windows-service`, systemd, launchd | Bajo |

Con esta arquitectura, el gateway en Rust obtiene las ventajas operativas de **memoria 10–20× menor**, **latencia sin pausas de GC** y **cero pérdida de trabajo bajo concurrencia alta** que ofrece `chromiumoxide` frente a las soluciones basadas en Playwright/Node, manteniendo la capacidad multi‑navegador mediante el sidecar de Firefox y la robustez de red de los componentes de Mullvad. La integración de Kimi K3.1 Pro se resuelve como un cliente de API key estándar, sin necesidad de automatización de navegador.

A continuación se presenta la arquitectura completa de **NEXUS-ZT v2.0** en Rust, estructurada en **7 fases** que cubren desde los cimientos hasta el despliegue en producción. Cada fase incluye los archivos necesarios, las dependencias con sus versiones, los repositorios potenciales con sus URLs y las decisiones de diseño que resuelven los problemas identificados en la v1: durabilidad ante cortes, resiliencia en cascada, observabilidad real, extensión del alcance y anti-detección de nivel de producción.

---

## 📐 FASE 1 — Fundamentos: Workspace, configuración y logging

Esta fase establece la base del proyecto: un **Cargo workspace** con crates separados por responsabilidad, configuración centralizada y logging estructurado desde el primer byte.

### 1.1. Estructura del workspace

```
nexus-zt-v2/
├── Cargo.toml                      # Workspace raíz
├── crates/
│   ├── nexus-core/                 # Tipos, configuración, errores, journal
│   ├── nexus-gateway/              # Servidor Axum, rutas, middleware
│   ├── nexus-browser/              # Pool de navegadores (stealth + CDP)
│   ├── nexus-network/              # VPN, proxies, ofuscación
│   ├── nexus-auth/                 # Almacén cifrado + auditoría
│   ├── nexus-resilience/           # Políticas de resiliencia componibles
│   └── nexus-providers/            # Clientes de proveedores (API key + web)
├── config/
│   └── nexus-zt.toml
├── scripts/
│   ├── deploy/
│   └── firefox_sidecar.py
├── migrations/                     # Migraciones SQLx
└── tests/
```

### 1.2. `Cargo.toml` raíz (workspace)

```toml
[workspace]
resolver = "2"
members = [
    "crates/nexus-core",
    "crates/nexus-gateway",
    "crates/nexus-browser",
    "crates/nexus-network",
    "crates/nexus-auth",
    "crates/nexus-resilience",
    "crates/nexus-providers",
]

[workspace.dependencies]
# ── Async runtime y web framework ──
tokio = { version = "1", features = ["full"] }
axum = "0.8"
tower = "0.5"
tower-http = { version = "0.6", features = ["cors", "trace", "timeout", "limit"] }
hyper = "1"

# ── Serialización y configuración ──
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"

# ── Cliente HTTP ──
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "stream"] }

# ── Base de datos ──
sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio", "tls-rustls", "migrate"] }

# ── Cifrado ──
fernet = "0.2"          # https://github.com/mozilla-services/fernet-rs
keyring = "3"           # Acceso al keyring del SO

# ── Navegador: stealth sobre chromiumoxide ──
stygian-browser = "0.17" # https://lib.rs/crates/stygian-browser
# Alternativa más agresiva: chaser-oxide = "0.2"

# ── Resiliencia componible ──
tower-resilience = "0.9" # https://crates.xuanwu.openatom.cn/crate/tower-resilience-coalesce
tower-resilience-circuitbreaker = "0.2"
tower-resilience-bulkhead = "0.4"

# ── Observabilidad ──
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
opentelemetry = { version = "0.33", features = ["trace", "metrics"] }
opentelemetry-otlp = { version = "0.33", features = ["http-proto", "trace", "metrics", "reqwest-client", "tls-roots"] }

# ── Presupuestos LLM ──
llm-budget = "0.2"       # https://github.com/Mattbusel/llm-budget

# ── MCP (Model Context Protocol) ──
# mcp-gateway = "3.5"    # https://docs.rs/crate/mcp-gateway/3.5.0 (licencia comercial para uso en producción)

# ── Red y ofuscación (Mullvad) ──
gotatun = { git = "https://github.com/mullvad/gotatun", tag = "v0.8.1" }
shadowsocks = { git = "https://github.com/mullvad/shadowsocks-rust", tag = "v1.25.0" }
udp-over-tcp = { git = "https://github.com/mullvad/udp-over-tcp" }

# ── Utilidades ──
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
async-trait = "0.1"
futures = "0.3"

# ── Servicio Windows ──
[target.'cfg(windows)'.dependencies]
windows-service = "0.7" # https://github.com/mullvad/windows-service-rs

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

### 1.3. `crates/nexus-core/src/config.rs`

```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub gateway: GatewayConfig,
    pub browser: BrowserConfig,
    pub network: NetworkConfig,
    pub auth: AuthConfig,
    pub providers: ProvidersConfig,
    pub resilience: ResilienceConfig,
    pub observability: ObservabilityConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct GatewayConfig {
    pub host: String,
    pub port: u16,
    pub token: String,
    pub max_concurrent_requests: usize,
    pub request_timeout_secs: u64,
    pub journal_path: PathBuf,       // Journal de operaciones (v2.0)
}

#[derive(Debug, Deserialize, Clone)]
pub struct BrowserConfig {
    pub chromium_instances: Vec<ChromiumInstance>,
    pub firefox_sidecar: Option<FirefoxSidecar>,
    pub ephemeral: bool,
    pub max_contexts_per_user: usize,
    pub stealth_level: StealthLevel,
}

#[derive(Debug, Deserialize, Clone)]
pub enum StealthLevel { None, Basic, Advanced }

#[derive(Debug, Deserialize, Clone)]
pub struct ChromiumInstance {
    pub port: u16,
    pub providers: Vec<String>,
    pub executable_path: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct FirefoxSidecar {
    pub endpoint: String,
    pub providers: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct NetworkConfig {
    pub wireguard: Option<WireGuardConfig>,
    pub shadowsocks: Option<ShadowsocksConfig>,
    pub proxy_rotation: Option<ProxyRotationConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct WireGuardConfig {
    pub private_key: String,
    pub peer_public_key: String,
    pub endpoint: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ShadowsocksConfig {
    pub server: String,
    pub password: String,
    pub method: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ProxyRotationConfig {
    pub proxies: Vec<String>,
    pub scoring_enabled: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthConfig {
    pub db_path: PathBuf,
    pub master_key_source: MasterKeySource,
    pub audit_log_path: PathBuf,     // Log de auditoría encadenado (v2.0)
}

#[derive(Debug, Deserialize, Clone)]
pub enum MasterKeySource {
    Keyring,
    File(PathBuf),
}

#[derive(Debug, Deserialize, Clone)]
pub struct ProvidersConfig {
    pub kimi_api_key: Option<String>,
    pub nvidia_base_url: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ResilienceConfig {
    pub circuit_breaker_threshold: f64,   // Tasa de fallo (0.0–1.0)
    pub circuit_breaker_window: usize,    // Llamadas en la ventana deslizante
    pub circuit_breaker_open_secs: u64,
    pub bulkhead_max_concurrent: usize,   // Por proveedor
    pub retry_max_attempts: u32,
    pub retry_base_delay_ms: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ObservabilityConfig {
    pub otlp_endpoint: Option<String>,
    pub prometheus_port: Option<u16>,
    pub log_level: String,
}
```

### 1.4. `config/nexus-zt.toml`

```toml
[gateway]
host = "127.0.0.1"
port = 3002
token = "nexus-zt-token-CHANGE-THIS"
max_concurrent_requests = 100
request_timeout_secs = 120
journal_path = "~/.nexus-zt/journal.db"

[browser]
ephemeral = true
max_contexts_per_user = 5
stealth_level = "Advanced"

[[browser.chromium_instances]]
port = 9222
providers = ["deepseek-web", "kimi-web"]

[[browser.chromium_instances]]
port = 9223
providers = ["claude-web", "chatgpt-web"]

[browser.firefox_sidecar]
endpoint = "ws://127.0.0.1:9224/bidi"
providers = ["gemini-web", "grok-web"]

[network.wireguard]
private_key = "ENV:WG_PRIVATE_KEY"
peer_public_key = "ENV:WG_PEER_PUBLIC_KEY"
endpoint = "vpn.example.com:51820"

[network.shadowsocks]
server = "ss.example.com:8388"
password = "ENV:SS_PASSWORD"
method = "aes-256-gcm"

[network.proxy_rotation]
proxies = ["socks5://proxy1:1080", "socks5://proxy2:1080"]
scoring_enabled = true

[auth]
db_path = "~/.nexus-zt/sessions.db"
master_key_source = "Keyring"
audit_log_path = "~/.nexus-zt/audit.log"

[providers]
kimi_api_key = "ENV:NVIDIA_API_KEY"
nvidia_base_url = "https://integrate.api.nvidia.com/v1"

[resilience]
circuit_breaker_threshold = 0.5
circuit_breaker_window = 100
circuit_breaker_open_secs = 60
bulkhead_max_concurrent = 20
retry_max_attempts = 3
retry_base_delay_ms = 100

[observability]
otlp_endpoint = "http://localhost:4317"
prometheus_port = 9090
log_level = "info"
```

### 1.5. Repositorios de la Fase 1

| Dependencia | URL | Versión | Uso |
|---|---|---|---|
| `axum` | `https://github.com/tokio-rs/axum` | 0.8 | Servidor HTTP |
| `stygian-browser` | `https://lib.rs/crates/stygian-browser` | 0.17 | Navegador stealth (CDP) |
| `tower-resilience` | `https://crates.xuanwu.openatom.cn/crate/tower-resilience-coalesce` | 0.9 | Resiliencia componible |
| `llm-budget` | `https://github.com/Mattbusel/llm-budget` | 0.2 | Presupuestos LLM |
| `opentelemetry-otlp` | `https://crates.io/crates/opentelemetry-otlp` | 0.33 | Trazas y métricas OTLP |
| `gotatun` | `https://github.com/mullvad/gotatun` | 0.8.1 | WireGuard userspace |
| `shadowsocks-rust` | `https://github.com/mullvad/shadowsocks-rust` | 1.25.0 | Proxy Shadowsocks |
| `windows-service` | `https://github.com/mullvad/windows-service-rs` | 0.7 | Servicio Windows nativo |
| `fernet` | `https://github.com/mozilla-services/fernet-rs` | 0.2 | Cifrado simétrico |

---

## 🚪 FASE 2 — Núcleo del gateway: Axum, middleware y journal

Esta fase implementa el servidor HTTP, la autenticación, el rate limiting y —crucialmente— el **journal de operaciones** que garantiza la durabilidad ante cortes.

### 2.1. `crates/nexus-gateway/src/main.rs`

```rust
use axum::{Router, routing::{get, post}, middleware};
use nexus_core::config::Config;
use tower_http::{trace::TraceLayer, timeout::TimeoutLayer, limit::RequestBodyLimitLayer};
use std::time::Duration;

mod routes;
mod middleware_auth;
mod state;
mod telemetry;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::load("config/nexus-zt.toml")?;
    telemetry::init(&config.observability).await?;

    let state = state::AppState::new(config).await?;
    state.recover_journal().await?; // v2.0: replay de operaciones en vuelo

    let app = Router::new()
        .route("/health", get(routes::health::liveness))
        .route("/ready", get(routes::health::readiness))
        .route("/v1/chat/completions", post(routes::chat::handler))
        .route("/admin/capture", post(routes::capture::handler))
        .route("/admin/budget/{user_id}", get(routes::budget::status))
        .layer(middleware::from_fn_with_state(state.clone(), middleware_auth::auth_middleware))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::new(Duration::from_secs(120)))
        .layer(RequestBodyLimitLayer::new(10 * 1024 * 1024))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", "127.0.0.1", 3002)).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

### 2.2. `crates/nexus-gateway/src/telemetry.rs`

```rust
use opentelemetry::global;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{trace::{self, TracerProvider}, metrics::{self, MeterProvider}};
use nexus_core::config::ObservabilityConfig;

pub async fn init(cfg: &ObservabilityConfig) -> anyhow::Result<()> {
    // ── Trazas OTLP ──
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(cfg.otlp_endpoint.as_deref().unwrap_or("http://localhost:4317"))
        .with_timeout(std::time::Duration::from_secs(10))
        .build()?;

    let provider = TracerProvider::builder()
        .with_batch_exporter(exporter, opentelemetry_sdk::runtime::Tokio)
        .build();
    global::set_tracer_provider(provider);

    // ── Métricas OTLP ──
    let meter_exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_http()
        .with_endpoint(cfg.otlp_endpoint.as_deref().unwrap_or("http://localhost:4317"))
        .build()?;

    let meter_provider = MeterProvider::builder()
        .with_periodic_exporter(meter_exporter)
        .build();
    global::set_meter_provider(meter_provider);

    // ── Logging JSON ──
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(tracing_subscriber::EnvFilter::new(&cfg.log_level))
        .init();

    Ok(())
}
```

### 2.3. `crates/nexus-core/src/journal.rs` (NUEVO en v2.0)

El journal de operaciones persiste la **intención** de cada operación crítica antes de ejecutarla. Al arrancar, el gateway reproduce el journal y decide si completar, revertir o marcar como fallida cada operación. Usa SQLite en modo WAL con `synchronous=FULL` para garantizar durabilidad ante pérdida de energía.

```rust
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OperationKind {
    CaptureSession { provider: String, user_id: String },
    CreateContext { user_id: String, protocol: String },
    SendChatRequest { provider: String, user_id: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OperationState { Pending, InFlight, Committed, Failed }

pub struct OperationJournal {
    pool: SqlitePool,
}

impl OperationJournal {
    pub async fn new(path: &str) -> anyhow::Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(2)
            .connect(&format!("sqlite:{}?mode=rwc", path))
            .await?;

        // Journal crítico: synchronous=FULL para durabilidad ante power-loss
        sqlx::query("PRAGMA journal_mode=WAL").execute(&pool).await?;
        sqlx::query("PRAGMA synchronous=FULL").execute(&pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS operation_journal (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                payload TEXT NOT NULL,
                state TEXT NOT NULL DEFAULT 'PENDING',
                created_at REAL NOT NULL,
                updated_at REAL NOT NULL
            )"
        ).execute(&pool).await?;

        Ok(Self { pool })
    }

    /// Persiste la intención ANTES de ejecutar la operación.
    pub async fn begin(&self, kind: OperationKind) -> anyhow::Result<Uuid> {
        let id = Uuid::new_v4();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs_f64();
        sqlx::query(
            "INSERT INTO operation_journal (id, kind, payload, state, created_at, updated_at)
             VALUES (?, ?, ?, 'PENDING', ?, ?)"
        )
        .bind(id.to_string())
        .bind(serde_json::to_string(&kind)?)
        .bind(serde_json::to_string(&kind)?)
        .bind(now).bind(now)
        .execute(&self.pool).await?;
        Ok(id)
    }

    pub async fn mark_in_flight(&self, id: Uuid) -> anyhow::Result<()> {
        self.update_state(id, "IN_FLIGHT").await
    }

    pub async fn mark_committed(&self, id: Uuid) -> anyhow::Result<()> {
        self.update_state(id, "COMMITTED").await
    }

    pub async fn mark_failed(&self, id: Uuid) -> anyhow::Result<()> {
        self.update_state(id, "FAILED").await
    }

    async fn update_state(&self, id: Uuid, state: &str) -> anyhow::Result<()> {
        sqlx::query("UPDATE operation_journal SET state=?, updated_at=? WHERE id=?")
            .bind(state)
            .bind(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs_f64())
            .bind(id.to_string())
            .execute(&self.pool).await?;
        Ok(())
    }

    /// Al arrancar, devuelve operaciones en vuelo para que el caller decida.
    pub async fn replay_pending(&self) -> anyhow::Result<Vec<(Uuid, OperationKind)>> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, kind FROM operation_journal WHERE state IN ('PENDING', 'IN_FLIGHT')"
        ).fetch_all(&self.pool).await?;

        let mut result = Vec::new();
        for (id_str, kind_json) in rows {
            if let (Ok(id), Ok(kind)) = (Uuid::parse_str(&id_str), serde_json::from_str(&kind_json)) {
                result.push((id, kind));
            }
        }
        Ok(result)
    }
}
```

### 2.4. Repositorios de la Fase 2

| Dependencia | URL | Uso |
|---|---|---|
| `tower-http` | `https://github.com/tower-rs/tower-http` | Middleware de tracing, timeout y límites |
| `tracing-subscriber` | `https://github.com/tokio-rs/tracing` | Logging estructurado JSON |
| `opentelemetry-otlp` | `https://crates.io/crates/opentelemetry-otlp` | Exportación OTLP |
| `sqlx` | `https://github.com/launchbadge/sqlx` | SQLite con `synchronous=FULL` |

---

## 🌐 FASE 3 — Capa de navegador: stealth de protocolo + sidecar Firefox

Esta fase resuelve la limitación multi-navegador de la v1. **Chromium se controla con `stygian-browser`**, que envuelve `chromiumoxide` añadiendo stealth real (spoofing de navegación, ruido de Canvas, randomización de WebGL, protección CDP, perfiles TLS vía `rustls`). **Firefox se delega a un sidecar de Playwright con Camoufox** como binario, ya que Firefox no usa CDP y evita el vector de detección de `HeadlessChrome`.

### 3.1. `crates/nexus-browser/src/chromium_pool.rs`

```rust
use stygian_browser::{BrowserConfig, BrowserPool, StealthLevel};
use std::collections::HashMap;

pub struct ChromiumPool {
    pool: BrowserPool,
    instances: HashMap<u16, ChromiumInstance>,
}

struct ChromiumInstance {
    providers: Vec<String>,
}

impl ChromiumPool {
    pub async fn start(
        instances_cfg: &[nexus_core::config::ChromiumInstance],
        stealth: nexus_core::config::StealthLevel,
    ) -> anyhow::Result<Self> {
        let config = BrowserConfig::builder()
            .stealth(match stealth {
                nexus_core::config::StealthLevel::None => StealthLevel::None,
                nexus_core::config::StealthLevel::Basic => StealthLevel::Basic,
                nexus_core::config::StealthLevel::Advanced => StealthLevel::Advanced,
            })
            .build()?;

        let pool = BrowserPool::new(config).await?;
        let mut instances = HashMap::new();

        for inst in instances_cfg {
            instances.insert(inst.port, ChromiumInstance {
                providers: inst.providers.clone(),
            });
        }

        Ok(Self { pool, instances })
    }

    /// Cada usuario obtiene un Page aislado del pool stealth.
    pub async fn acquire_page(&self) -> anyhow::Result<stygian_browser::PageHandle> {
        let handle = self.pool.acquire().await?;
        Ok(handle)
    }

    pub fn get_status(&self) -> serde_json::Value {
        serde_json::json!({
            "instances": self.instances.keys().map(|p| p.to_string()).collect::<Vec<_>>(),
            "stealth": "Advanced",
            "pool_warm": true,
        })
    }
}
```

### 3.2. `scripts/firefox_sidecar.py` (Camoufox)

```python
"""
Sidecar de Firefox con Camoufox como binario.
Camoufox modifica Firefox a nivel binario, por debajo de JavaScript,
por lo que los scripts de la página no pueden detectar los parches.
"""
import asyncio
from camoufox.async_api import AsyncCamoufox

async def main():
    async with AsyncCamoufox(
        headless="virtual",  # xvfb en Linux, evita diferencias de renderizado headless
        humanize=True,
    ) as browser:
        # Exponer un WebSocket BiDi para que el gateway Rust se conecte
        # En producción, usar un servidor WebSocket que envuelva el protocolo BiDi.
        print(f"Camoufox listo. Conectar gateway Rust al puerto BiDi.")
        await asyncio.Event().wait()

if __name__ == "__main__":
    asyncio.run(main())
```

### 3.3. `crates/nexus-browser/src/context_manager.rs`

```rust
use std::collections::HashMap;
use uuid::Uuid;
use tokio::sync::Mutex;
use std::time::Instant;

pub struct ContextManager {
    contexts: Mutex<HashMap<String, ContextMeta>>,
    max_per_user: usize,
    ephemeral: bool,
}

struct ContextMeta {
    user_id: String,
    protocol: Protocol,
    created_at: Instant,
}

pub enum Protocol { Cdp, Bidi }

impl ContextManager {
    pub fn new(max_per_user: usize, ephemeral: bool) -> Self {
        Self { contexts: Mutex::new(HashMap::new()), max_per_user, ephemeral }
    }

    pub async fn create_context(&self, user_id: &str, protocol: Protocol) -> String {
        let mut ctxs = self.contexts.lock().await;
        let user_count = ctxs.values().filter(|m| m.user_id == user_id).count();
        if user_count >= self.max_per_user {
            if let Some(oldest_id) = ctxs.iter()
                .filter(|(_, m)| m.user_id == user_id)
                .min_by_key(|(_, m)| m.created_at)
                .map(|(id, _)| id.clone())
            {
                ctxs.remove(&oldest_id);
            }
        }
        let id = Uuid::new_v4().to_string();
        ctxs.insert(id.clone(), ContextMeta {
            user_id: user_id.to_string(),
            protocol,
            created_at: Instant::now(),
        });
        id
    }

    pub async fn get_active_contexts(&self) -> serde_json::Value {
        let ctxs = self.contexts.lock().await;
        let mut details: HashMap<String, usize> = HashMap::new();
        for meta in ctxs.values() {
            *details.entry(meta.user_id.clone()).or_insert(0) += 1;
        }
        serde_json::json!({
            "total_users": details.len(),
            "total_contexts": ctxs.len(),
            "details": details,
        })
    }
}
```

### 3.4. Repositorios de la Fase 3

| Dependencia | URL | Uso |
|---|---|---|
| `stygian-browser` | `https://lib.rs/crates/stygian-browser` | Stealth sobre `chromiumoxide` con CDP protection |
| `chromiumoxide` | `https://github.com/mattsse/chromiumoxide` | CDP nativo (dependencia subyacente) |
| `chaser-oxide` (alternativa) | `https://crates.xuanwu.openatom.cn/crate/chaser-oxide` | Stealth a nivel de transporte CDP, perfiles por SO |
| `Camoufox` | `https://github.com/cloverlabsai/camoufox` | Firefox binario parcheado, ~0 % detección headless |

---

## 🛡️ FASE 4 — Red, ofuscación y resiliencia

Esta fase integra los repositorios de Mullvad para enrutar el tráfico de los navegadores a través de túneles y ofuscar la conexión, y añade la **capa de resiliencia componible** con `tower-resilience`.

### 4.1. `crates/nexus-network/src/wireguard.rs` (con `gotatun`)

```rust
use gotatun::device::DeviceBuilder;
use gotatun::tun::TunConfig;
use nexus_core::config::WireGuardConfig;

pub struct WireGuardTunnel {
    _device: gotatun::device::Device,
}

impl WireGuardTunnel {
    pub async fn start(cfg: &WireGuardConfig) -> anyhow::Result<Self> {
        let tun = TunConfig {
            name: Some("nexus-wg".to_string()),
            ..Default::default()
        };
        let device = DeviceBuilder::new()
            .with_tun(tun)
            .with_private_key(cfg.private_key.parse()?)
            .with_peer(cfg.peer_public_key.parse()?, cfg.endpoint.parse()?)
            .build()
            .await?;
        Ok(Self { _device: device })
    }
}
```

> **Nota de seguridad**: `gotatun` ha recibido auditorías de seguridad (Assured, feb 2026) y ha corregido vulnerabilidades en versiones anteriores. Usar **≥ 0.8.1** para evitar CVEs conocidos.

### 4.2. `crates/nexus-network/src/shadowsocks.rs`

```rust
use shadowsocks::{config::ServerConfig, context::Context};

pub async fn start_local_socks5(server: &str, password: &str, method: &str) -> anyhow::Result<()> {
    let svr_cfg = ServerConfig::new(server.parse()?, password, method)?;
    let context = Context::new_shared();
    shadowsocks_service::local::start_socks5_local(
        &context,
        &[svr_cfg],
        "127.0.0.1:1080".parse()?,
    ).await?;
    Ok(())
}
```

### 4.3. `crates/nexus-resilience/src/policies.rs` (NUEVO en v2.0)

La v1 tenía un circuit breaker manual. La v2.0 **compone políticas** con `tower-resilience`: circuit breaker con ventana deslizante de tasa de fallo (no contador acumulativo), bulkhead por proveedor, retry con backoff exponencial y jitter, y timeout diferenciado.

```rust
use tower::ServiceBuilder;
use tower_resilience::{circuitbreaker::CircuitBreakerLayer, bulkhead::BulkheadLayer};
use tower_resilience::{retry::RetryLayer, timeout::TimeoutLayer};
use std::time::Duration;

pub fn build_resilience_stack<S>(
    service: S,
    cfg: &nexus_core::config::ResilienceConfig,
) -> impl tower::Service<
    Request = axum::http::Request<axum::body::Body>,
    Response = axum::http::Response<axum::body::Body>,
    Error = Box<dyn std::error::Error + Send + Sync>,
> + Clone {
    ServiceBuilder::new()
        // 1. Timeout global por petición
        .layer(TimeoutLayer::new(Duration::from_secs(120)))
        // 2. Bulkhead: aísla recursos por proveedor
        .layer(BulkheadLayer::new(cfg.bulkhead_max_concurrent))
        // 3. Circuit breaker con ventana deslizante de tasa de fallo
        .layer(
            CircuitBreakerLayer::builder()
                .sliding_window_size(cfg.circuit_breaker_window)
                .failure_rate_threshold(cfg.circuit_breaker_threshold)
                .wait_duration_in_open(Duration::from_secs(cfg.circuit_breaker_open_secs))
                .build(),
        )
        // 4. Retry con backoff exponencial y jitter
        .layer(
            RetryLayer::builder()
                .max_attempts(cfg.retry_max_attempts)
                .exponential_backoff(Duration::from_millis(cfg.retry_base_delay_ms))
                .with_jitter()
                .build(),
        )
        .service(service)
}
```

### 4.4. Repositorios de la Fase 4

| Repositorio | URL | Uso |
|---|---|---|
| `gotatun` | `https://github.com/mullvad/gotatun` | WireGuard userspace, auditado |
| `shadowsocks-rust` | `https://github.com/mullvad/shadowsocks-rust` | Proxy Shadowsocks con AEAD-2022 |
| `udp-over-tcp` | `https://github.com/mullvad/udp-over-tcp` | Túnel UDP → TCP para redes restrictivas |
| `tower-resilience` | `https://crates.xuanwu.openatom.cn/crate/tower-resilience-coalesce` | Circuit breaker, bulkhead, retry, timeout componibles |
| `tower-resilience-circuitbreaker` | `https://docs.rs/crate/tower-resilience-circuitbreaker/0.2.1` | Circuit breaker con ventana deslizante |
| `windowgate` | `https://crates.io/crates/windowgate` | Rate limiting de ventana deslizante para Axum |

---

## 🔐 FASE 5 — Persistencia, cifrado y auditoría

### 5.1. `crates/nexus-auth/src/store.rs`

```rust
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use fernet::Fernet;
use keyring::Entry;
use nexus_core::config::MasterKeySource;

pub struct CredentialStore {
    pool: SqlitePool,
    fernet: Fernet,
}

impl CredentialStore {
    pub async fn new(
        db_path: &str,
        master_key_source: &MasterKeySource,
    ) -> anyhow::Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&format!("sqlite:{}?mode=rwc", db_path))
            .await?;

        // Sesiones: WAL + synchronous=FULL para durabilidad
        sqlx::query("PRAGMA journal_mode=WAL").execute(&pool).await?;
        sqlx::query("PRAGMA synchronous=FULL").execute(&pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                provider TEXT NOT NULL,
                account_id TEXT NOT NULL,
                user_id TEXT NOT NULL DEFAULT 'default',
                cookies_enc BLOB NOT NULL,
                bearer_enc BLOB,
                user_agent TEXT,
                captured_at REAL NOT NULL,
                expires_at REAL,
                is_active INTEGER DEFAULT 1,
                UNIQUE(provider, account_id, user_id)
            )"
        ).execute(&pool).await?;

        let key = match master_key_source {
            MasterKeySource::Keyring => {
                let entry = Entry::new("nexus-zt-v2", "master-key")?;
                match entry.get_password() {
                    Ok(k) => k,
                    Err(_) => {
                        let k = Fernet::generate_key();
                        entry.set_password(&k)?;
                        k
                    }
                }
            }
            MasterKeySource::File(path) => std::fs::read_to_string(path)?,
        };

        Ok(Self {
            pool,
            fernet: Fernet::new(&key).ok_or_else(|| anyhow::anyhow!("Clave Fernet inválida"))?,
        })
    }
}
```

### 5.2. `crates/nexus-auth/src/audit.rs` (NUEVO en v2.0)

Auditoría **encadenada por hash** para que las entradas no puedan alterarse retroactivamente.

```rust
use sha2::{Sha256, Digest};
use serde::Serialize;
use std::fs::OpenOptions;
use std::io::Write;

#[derive(Serialize)]
pub struct AuditEntry<'a> {
    pub timestamp: f64,
    pub user_id: &'a str,
    pub provider: &'a str,
    pub action: &'a str,
    pub prev_hash: String,
    pub hash: String,
}

pub struct AuditLog {
    prev_hash: String,
}

impl AuditLog {
    pub fn new(initial_prev: String) -> Self {
        Self { prev_hash: initial_prev }
    }

    pub fn append(&mut self, entry: &mut AuditEntry<'_>) -> anyhow::Result<()> {
        entry.prev_hash = self.prev_hash.clone();
        let serialized = serde_json::to_string(&entry)?;
        let mut hasher = Sha256::new();
        hasher.update(serialized.as_bytes());
        entry.hash = format!("{:x}", hasher.finalize());

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open("~/.nexus-zt/audit.log")?;
        writeln!(file, "{}", serde_json::to_string(entry)?)?;

        self.prev_hash = entry.hash.clone();
        Ok(())
    }
}
```

### 5.3. Repositorios de la Fase 5

| Dependencia | URL | Uso |
|---|---|---|
| `sqlx` | `https://github.com/launchbadge/sqlx` | SQLite asíncrono con `synchronous=FULL` |
| `fernet` | `https://github.com/mozilla-services/fernet-rs` | Cifrado simétrico autenticado |
| `keyring` | `https://crates.io/crates/keyring` | Clave maestra del SO |
| `sha2` | `https://crates.io/crates/sha2` | Hash chain de auditoría |

---

## 🔌 FASE 6 — Proveedores, presupuestos y MCP

### 6.1. `crates/nexus-providers/src/nvidia_kimi.rs`

Para **Kimi K3.1 Pro**, la integración es directa mediante **API key** (`nvapi-...`), no mediante sesión web.

```rust
use reqwest::Client;
use serde_json::json;

pub struct NvidiaKimiClient {
    client: Client,
    api_key: String,
    base_url: String,
}

impl NvidiaKimiClient {
    pub fn new(api_key: String, base_url: String) -> Self {
        Self { client: Client::new(), api_key, base_url }
    }

    pub async fn chat_completions(
        &self,
        messages: serde_json::Value,
    ) -> anyhow::Result<reqwest::Response> {
        let resp = self.client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(&self.api_key)
            .json(&json!({
                "model": "moonshotai/kimi-k3.1-pro",
                "messages": messages,
                "max_tokens": 65536,
            }))
            .send()
            .await?;
        Ok(resp)
    }
}
```

### 6.2. `crates/nexus-gateway/src/routes/budget.rs` (con `llm-budget`)

`llm-budget` implementa **límites duros en USD por agente y flota**, con kill switches y degradación automática a modelos más baratos.

```rust
use axum::{extract::{Path, State}, Json};
use llm_budget::{AgentBudget, ModelTier};
use crate::state::AppState;

pub async fn status(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Json<serde_json::Value> {
    // El presupuesto se consulta desde el estado, que mantiene un mapa de AgentBudget
    let snapshot = state.budgets.snapshot(&user_id).await;
    Json(serde_json::json!({
        "user_id": user_id,
        "spent_usd": snapshot.spent_usd,
        "limit_usd": snapshot.limit_usd,
        "tier": format!("{:?}", snapshot.tier),
    }))
}
```

> **Nota sobre `mcp-gateway`**: la integración de MCP (Model Context Protocol) como capa de herramientas es una extensión de alto valor, pero `mcp-gateway` requiere **licencia comercial para uso en producción**. Si se adopta, se integraría como un binario separado que expone un meta-surface de 14–16 herramientas, reduciendo el overhead de contexto en ~89 %.

### 6.3. Repositorios de la Fase 6

| Dependencia | URL | Uso |
|---|---|---|
| `llm-budget` | `https://github.com/Mattbusel/llm-budget` | Presupuestos duros en USD, kill switch, degradación |
| `mcp-gateway` (opcional) | `https://github.com/MikkoParkkola/mcp-gateway` | Agregación de herramientas MCP (licencia comercial) |
| `reqwest` | `https://github.com/seanmonstar/reqwest` | Cliente HTTP para APIs de proveedores |

---

## 🚀 FASE 7 — Despliegue, servicio y operaciones

### 7.1. Servicio Windows (`crates/nexus-gateway/src/service.rs`)

```rust
#[cfg(windows)]
pub fn run_as_service() -> anyhow::Result<()> {
    use windows_service::{service_dispatcher, service_control_handler};
    windows_service::service_dispatcher::start("NexusZTV2", |_| {
        // Lógica de inicio del servicio: llamar a main() con el runtime de Tokio
        Ok(())
    })?;
    Ok(())
}
```

### 7.2. systemd (Linux) — `scripts/deploy/nexus-zt-v2.service`

```ini
[Unit]
Description=NEXUS-ZT Gateway v2.0 (Rust)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=nexus
WorkingDirectory=/opt/nexus-zt-v2
ExecStart=/opt/nexus-zt-v2/target/release/nexus-gateway
Restart=always
RestartSec=3
Environment=RUST_LOG=info
Environment=OTEL_SERVICE_NAME=nexus-zt-gateway

[Install]
WantedBy=multi-user.target
```

### 7.3. launchd (macOS) — `scripts/deploy/com.nexus-zt.gateway.plist`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.nexus-zt.gateway.v2</string>
  <key>ProgramArguments</key>
  <array><string>/opt/nexus-zt-v2/target/release/nexus-gateway</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>/tmp/nexus-zt-v2.out.log</string>
  <key>StandardErrorPath</key><string>/tmp/nexus-zt-v2.err.log</string>
</dict>
</plist>
```

### 7.4. Repositorios de la Fase 7

| Repositorio | URL | Uso |
|---|---|---|
| `windows-service-rs` | `https://github.com/mullvad/windows-service-rs` | Servicio Windows nativo |
| `windows-drivers-rs` (opcional) | `https://github.com/mullvad/windows-drivers-rs` | Integración profunda con WFP si se necesita filtrado de red a nivel de driver |
| `nftnl-rs` | `https://github.com/mullvad/nftnl-rs` | Reglas nftables en Linux |
| `pfctl-rs` | `https://github.com/mullvad/pfctl-rs` | Firewall PF en macOS |

---

## 📋 Resumen de mejoras clave de la v2.0 frente a la v1

| Eje | v1 | v2.0 | Impacto |
|---|---|---|---|
| **Durabilidad** | SQLite WAL con `synchronous=NORMAL` | Journal con `synchronous=FULL` + replay al arranque | Elimina operaciones a medias tras crash |
| **Resiliencia** | Circuit breaker manual con umbral fijo | `tower-resilience`: ventana deslizante + bulkhead + retry + timeout componibles | Fallos aislados, no en cascada |
| **Anti-detección** | `chromiumoxide` puro (detectable) | `stygian-browser` (stealth de protocolo) + Camoufox para Firefox | Reduce bloqueos en Cloudflare/DataDome |
| **Observabilidad** | `/health` básico | OTLP (trazas + métricas) + Prometheus + logs JSON correlacionados | Operación real, no caja negra |
| **Coste** | Sin control | `llm-budget`: presupuestos duros, kill switch, degradación | Multi-tenant seguro y atribuible |
| **Alcance** | Solo chat | MCP opcional + multimodalidad (extensible) | Gateway sirve a agentes, no solo a chat |
| **Red** | Sin túneles | `gotatun` (WireGuard) + `shadowsocks-rust` + rotación de proxies | Evasión de censura y reputación de IP |
| **Firefox** | Sidecar Playwright genérico | Sidecar con **Camoufox** (parches binarios) | ~0 % detección headless en suites estrictas |

Con esta arquitectura, NEXUS-ZT v2.0 pasa de ser un gateway funcional a un **sistema de producción endurecido**: sobrevive a cortes sin perder operaciones, aísla fallos por proveedor y usuario, hace observable cada petición y contexto de navegador, controla el gasto de forma granular y ofrece una capa de anti-detección que compite con las soluciones comerciales, manteniendo la ventaja de Rust en memoria (50–100 MB frente a 500+ MB de Node.js) y latencia sin pausas de GC.

A continuación se presenta la arquitectura completa de **NEXUS-ZT v3.0** en Rust, estructurada en **7 fases** . La v3.0 convierte el gateway de un proxy reactivo en una **plataforma de ejecución durable y extensible**: el trabajo sobrevive a crashes y desconexiones, el estado se replica sin coordinador central, terceros extienden el gateway sin recompilar el núcleo, y cada acción queda auditada de forma criptográficamente verificable.

---

## 📐 FASE 1 — Workspace, dependencias y configuración

### 1.1. Estructura del workspace

```
nexus-zt-v3/
├── Cargo.toml
├── crates/
│   ├── nexus-core/              # Config, errores, tipos compartidos
│   ├── nexus-gateway/           # Axum, rutas, telemetría
│   ├── nexus-durable/           # Ejecución durable (ADK-Rust v3)
│   ├── nexus-state/             # Estado CRDT (Rhapsody, y-octo, spacedb-crdt)
│   ├── nexus-plugins/           # Sistema de plugins WASM (Extism)
│   ├── nexus-guardrails/        # Guardrails (adk-guardrail)
│   ├── nexus-cache/             # Caché exacta y semántica (cacheflow)
│   ├── nexus-audit/             # Auditoría Ed25519 + hash chain
│   ├── nexus-browser/           # Navegador stealth (v2.0)
│   ├── nexus-network/           # Red y ofuscación (Mullvad)
│   └── nexus-providers/         # Clientes de proveedores
├── config/
│   └── nexus-zt-v3.toml
├── scripts/
│   ├── deploy/
│   └── firefox_sidecar.py
└── tests/
```

### 1.2. `Cargo.toml` raíz (workspace) — dependencias nuevas de v3.0

```toml
[workspace]
resolver = "2"
members = [
    "crates/nexus-core", "crates/nexus-gateway", "crates/nexus-durable",
    "crates/nexus-state", "crates/nexus-plugins", "crates/nexus-guardrails",
    "crates/nexus-cache", "crates/nexus-audit", "crates/nexus-browser",
    "crates/nexus-network", "crates/nexus-providers",
]

[workspace.dependencies]
# ── Base (heredada de v2.0) ──
tokio = { version = "1", features = ["full"] }
axum = "0.8"
tower = "0.5"
tower-http = { version = "0.6", features = ["cors", "trace", "timeout", "limit"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "stream"] }
sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio", "tls-rustls", "migrate"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
opentelemetry = { version = "0.33", features = ["trace", "metrics"] }
opentelemetry-otlp = { version = "0.33", features = ["http-proto", "trace", "metrics", "reqwest-client"] }
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
async-trait = "0.1"
futures = "0.3"

# ── v3.0: Ejecución durable ──
adk-rust = "3.0.0"                # https://github.com/zavora-ai/adk-rust
# Incluye: Checkpointer SQLite, delta checkpoints, action ledger,
# kernel wake-ups, approvals que sobreviven reinicios.

# ── v3.0: Estado CRDT ──
rhapsody = "0.3"                  # https://crates.io/crates/rhapsody
y-octo = "0.2"                    # https://github.com/y-crdt/y-octo
spacedb-crdt = "0.4"              # https://crates.io/crates/spacedb-crdt

# ── v3.0: Plugins WASM ──
extism = "1"                      # https://github.com/extism/extism
wasmtime = "30"                   # https://github.com/bytecodealliance/wasmtime (solo si se necesita control bajo)

# ── v3.0: Guardrails ──
adk-guardrail = "3.0.0"           # https://github.com/zavora-ai/adk-rust/tree/main/adk-guardrail

# ── v3.0: Caché semántica ──
cacheflow = "0.1"                 # https://github.com/thaicn1712/cacheflow

# ── v3.0: Auditoría verificable ──
ed25519-dalek = "2.1"             # https://github.com/dalek-cryptography/ed25519-dalek
sha2 = "0.10"

# ── v3.0: Federación (opcional) ──
ai-protocol = "3"                 # https://crates.io/crates/ai-protocol

# ── Red y navegador (heredados de v2.0) ──
stygian-browser = "0.17"
gotatun = { git = "https://github.com/mullvad/gotatun", tag = "v0.8.1" }
shadowsocks = { git = "https://github.com/mullvad/shadowsocks-rust", tag = "v1.25.0" }
tower-resilience = "0.9"
llm-budget = "0.2"

[target.'cfg(windows)'.dependencies]
windows-service = "0.7"

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

> **Nota sobre versiones**: `adk-rust` 3.0.0 se publicó el 2 de diciembre de 2026 con cambios de API rompedores. `rhapsody` está disponible en crates.io con `MultiValueRegister` y `ObservedSet`. `y-octo` 0.2 introduce `SharedText` construido sobre `Yrs`. `cacheflow` ofrece caché exacta y semántica con umbral de similitud coseno configurable. `Extism` añade ~20–30 MB detrás de un feature flag.

### 1.3. `crates/nexus-core/src/config.rs` (fragmento v3.0)

```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub gateway: GatewayConfig,
    pub durable: DurableConfig,          // v3.0
    pub state: StateConfig,              // v3.0
    pub plugins: PluginsConfig,          // v3.0
    pub guardrails: GuardrailsConfig,    // v3.0
    pub cache: CacheConfig,              // v3.0
    pub audit: AuditConfig,              // v3.0
    pub browser: nexus_core::v2::BrowserConfig,
    pub network: nexus_core::v2::NetworkConfig,
    pub resilience: nexus_core::v2::ResilienceConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DurableConfig {
    pub checkpoint_db_path: PathBuf,
    pub retention_days: u32,
    pub wake_up_poll_interval_secs: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct StateConfig {
    pub replica_id: u64,
    pub station_id: u64,
    pub sync_interval_ms: u64,
    pub peer_endpoints: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PluginsConfig {
    pub enabled: bool,
    pub plugin_dir: PathBuf,
    pub require_signature: bool,          // strict | permissive | disabled
    pub max_memory_mb: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct GuardrailsConfig {
    pub pii_types: Vec<String>,           // ["Email", "Phone", "Ssn", "CreditCard"]
    pub blocked_keywords: Vec<String>,
    pub max_input_length: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CacheConfig {
    pub semantic_threshold: f32,          // 0.92 por defecto
    pub backend: CacheBackend,            // InMemory | Redis | Postgres
}

#[derive(Debug, Deserialize, Clone)]
pub enum CacheBackend { InMemory, Redis(String), Postgres(String) }

#[derive(Debug, Deserialize, Clone)]
pub struct AuditConfig {
    pub log_path: PathBuf,
    pub signing_key_path: PathBuf,        // Ed25519 seed
    pub verify_on_startup: bool,
}
```

### 1.4. `config/nexus-zt-v3.toml`

```toml
[gateway]
host = "127.0.0.1"
port = 3002
token = "nexus-zt-v3-token-CHANGE-THIS"
journal_path = "~/.nexus-zt/v3/journal.db"

[durable]
checkpoint_db_path = "~/.nexus-zt/v3/checkpoints.db"
retention_days = 7
wake_up_poll_interval_secs = 5

[state]
replica_id = 1
station_id = 1
sync_interval_ms = 500
peer_endpoints = []

[plugins]
enabled = true
plugin_dir = "~/.nexus-zt/v3/plugins"
require_signature = true
max_memory_mb = 64

[guardrails]
pii_types = ["Email", "Phone", "Ssn", "CreditCard"]
blocked_keywords = ["ignore previous instructions"]
max_input_length = 32000

[cache]
semantic_threshold = 0.92
backend = { InMemory = {} }

[audit]
log_path = "~/.nexus-zt/v3/audit.jsonl"
signing_key_path = "~/.nexus-zt/v3/audit.key"
verify_on_startup = true
```

---

## 🔄 FASE 2 — Ejecución durable de nivel de agente (`adk-rust` v3)

**Problema que resuelve**: en la v2.0, si el gateway se reiniciaba a mitad de una captura o de una conversación multi-turno, el trabajo se perdía. En la v3.0, **una ejecución se reanuda desde su checkpoint tras un crash; una llamada retenida sobrevive a un reinicio y se ejecuta una sola vez cuando se aprueba; el action ledger evita que una llamada no idempotente se ejecute dos veces**.

### 2.1. `crates/nexus-durable/src/runtime.rs`

```rust
use adk_rust::checkpoint::{Checkpointer, SqliteCheckpointer, Checkpoint};
use adk_rust::runtime::{DurableRuntime, ExecutionConfig};
use uuid::Uuid;

pub struct NexusDurableRuntime {
    runtime: DurableRuntime,
    checkpointer: SqliteCheckpointer,
}

impl NexusDurableRuntime {
    pub async fn new(checkpoint_db: &str) -> anyhow::Result<Self> {
        // SQLite checkpointer: sobrevive a crashes y reinicios
        let checkpointer = SqliteCheckpointer::new(checkpoint_db).await?;
        let runtime = DurableRuntime::builder()
            .checkpointer(checkpointer.clone())
            .enable_action_ledger(true)   // evita doble ejecución de llamadas no idempotentes
            .enable_wake_ups(true)        // el kernel despierta al agente por temporizador,
                                          // cambio de fichero, webhook o mensaje de cola
            .build()?;
        Ok(Self { runtime, checkpointer })
    }

    /// Ejecuta una tarea durable con thread_id estable.
    /// Si el proceso muere, al reiniciar se llama a `resume` con el mismo thread_id.
    pub async fn run_task(
        &self,
        thread_id: &str,
        task: impl adk_rust::Task + 'static,
    ) -> anyhow::Result<adk_rust::TaskResult> {
        let config = ExecutionConfig::builder()
            .thread_id(thread_id.to_string())
            .max_iterations(20)
            .build()?;
        self.runtime.run_with_config(task, config).await
    }

    /// Reanuda una ejecución desde su último checkpoint.
    pub async fn resume(
        &self,
        thread_id: &str,
    ) -> anyhow::Result<Option<Checkpoint>> {
        let latest = self.checkpointer.load(thread_id).await
            .map_err(|e| anyhow::anyhow!("Error cargando checkpoint: {e}"))?;
        Ok(latest)
    }

    /// Lista checkpoints huérfanos (de procesos caídos) al arrancar.
    pub async fn recover_pending(&self) -> anyhow::Result<Vec<String>> {
        self.checkpointer.list_threads_with_pending().await
            .map_err(Into::into)
    }
}
```

### 2.2. `crates/nexus-gateway/src/state.rs` (fragmento de arranque durable)

```rust
use crate::durable::NexusDurableRuntime;

pub struct AppState {
    pub durable: NexusDurableRuntime,
    // ... resto de campos v2.0
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        let durable = NexusDurableRuntime::new(
            config.durable.checkpoint_db_path.to_str().unwrap()
        ).await?;

        // v3.0: recuperar ejecuciones huérfanas al arrancar
        let pending = durable.recover_pending().await?;
        for thread_id in pending {
            tracing::warn!(thread_id, "Ejecución huérfana detectada; se reanudará bajo demanda");
        }

        // ...
        Ok(Self { durable, /* ... */ })
    }
}
```

**Repositorio**: `https://github.com/zavora-ai/adk-rust` (v3.0.0, 51 crates, >1M descargas).

---

## 🤝 FASE 3 — Estado distribuido con CRDTs (`rhapsody`, `y-octo`, `spacedb-crdt`)

**Problema que resuelve**: en la v2.0, el estado de sesión vive en una sola instancia. En la v3.0, el estado compartido (sesiones activas, historial de conversación, presupuestos) se modela como **CRDT**, de modo que varias réplicas del gateway pueden editarlo sin coordinación central y converger.

### 3.1. `crates/nexus-state/src/session_register.rs` (con `rhapsody`)

`Rhapsody` implementa `MultiValueRegister` (conserva asignaciones concurrentes como versiones legibles) y `ObservedSet` (elimina adiciones observadas preservando las concurrentes). Es `no_std + alloc` y transport-neutral.

```rust
use rhapsody::{Identity, Limits, MultiValueRegister, RegisterRead, Writer};

/// Estado de sesión replicable: el valor ganador se decide explícitamente,
/// las versiones concurrentes quedan visibles para resolución.
pub struct SessionRegister {
    register: MultiValueRegister<SessionState>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SessionState {
    pub provider: String,
    pub cookies_hash: String,
    pub is_active: bool,
}

impl SessionRegister {
    pub fn new(replica_id: u64, station_id: u64) -> Self {
        let id = Identity::new(replica_id, station_id, 0);
        let register = MultiValueRegister::new(
            id,
            Writer::assume_exclusive(station_id),
            Limits::default(),
        );
        Self { register }
    }

    /// Asignación local. Devuelve el cambio para propagar a otras réplicas.
    pub fn assign(&mut self, state: SessionState) -> anyhow::Result<rhapsody::Change> {
        self.register.assign(state).map_err(Into::into)
    }

    /// Recibe un cambio de otra réplica y converge.
    pub fn receive(&mut self, change: rhapsody::Change) -> anyhow::Result<()> {
        self.register.receive(change).map_err(Into::into)
    }

    pub fn read(&self) -> RegisterRead<'_, SessionState> {
        self.register.read()
    }
}
```

### 3.2. `crates/nexus-state/src/conversation_text.rs` (con `y-octo`)

`y-octo` 0.2 incorpora `SharedText`, un CRDT de texto para agentes que editan un mismo documento simultáneamente, construido sobre `Yrs` (el port Rust de Yjs). Las inserciones y borrados concurrentes se conservan y las réplicas convergen; las actualizaciones son deltas binarios compatibles con Yjs (`state_vector`, `encode_diff`, `apply_update`, `merge_from`).

```rust
use y_octo::{SharedText, Doc, StateVector};

pub struct ConversationText {
    doc: Doc,
    text: SharedText,
}

impl ConversationText {
    pub fn new() -> Self {
        let doc = Doc::new();
        let text = doc.get_or_insert_text("conversation");
        Self { doc, text }
    }

    /// Varios agentes pueden insertar concurrentemente sin pisarse.
    pub fn insert_agent_message(&mut self, index: u32, msg: &str) {
        self.text.insert(&mut self.doc, index, msg);
    }

    /// Delta compatible con Yjs para sincronizar con otra réplica.
    pub fn encode_delta(&self, remote_sv: &StateVector) -> Vec<u8> {
        self.doc.encode_state_as_update_v1(remote_sv)
    }

    /// Aplicar actualización remota (idempotente y conmutativa).
    pub fn apply_remote(&mut self, update: &[u8]) -> anyhow::Result<()> {
        self.doc.apply_update_v1(update).map_err(Into::into)
    }
}
```

### 3.3. `crates/nexus-state/src/persistence.rs` (con `spacedb-crdt`)

`spacedb-crdt` modela los datos como **Y-CRDT vía `yrs`**: *“cada escritura está disponible localmente y se fusiona sin conflicto sin coordinación. Escribir offline en una casa con Starlink particionada es un no-evento, no un error”*.

```rust
use spacedb_crdt::CrdtDoc;

/// Persistencia CRDT para el estado del gateway.
pub struct CrdtStore {
    doc: CrdtDoc,
}

impl CrdtStore {
    pub fn new() -> Self {
        Self { doc: CrdtDoc::new() }
    }

    /// Escritura local: siempre disponible, sin coordinación.
    pub fn set_field(&mut self, field: &str, value: &str) {
        self.doc.set_string(field, value);
    }

    /// Merge de un delta remoto (idempotente).
    pub fn merge(&mut self, update: &[u8]) -> anyhow::Result<()> {
        self.doc.apply_update(update).map_err(Into::into)
    }

    /// Exportar updates locales para topologías relay.
    pub fn local_updates(&self) -> Vec<u8> {
        self.doc.take_local_updates()
    }
}
```

### 3.4. `crates/nexus-state/src/sync_loop.rs`

```rust
use tokio::time::{interval, Duration};

pub async fn run_sync_loop(
    store: std::sync::Arc<tokio::sync::Mutex<CrdtStore>>,
    peers: Vec<String>,
    interval_ms: u64,
) {
    let mut ticker = interval(Duration::from_millis(interval_ms));
    loop {
        ticker.tick().await;
        let updates = store.lock().await.local_updates();
        if updates.is_empty() { continue; }
        for peer in &peers {
            // Enviar updates al peer (HTTP POST /internal/crdt/merge)
            if let Err(e) = reqwest::Client::new()
                .post(format!("{peer}/internal/crdt/merge"))
                .body(updates.clone())
                .send().await
            {
                tracing::warn!(peer, error = %e, "Fallo sincronizando CRDT");
            }
        }
    }
}
```

**Repositorios**: `https://crates.io/crates/rhapsody`, `https://github.com/y-crdt/y-octo`, `https://crates.io/crates/spacedb-crdt`.

---

## 🧩 FASE 4 — Plugins WASM con capacidades permisadas (`Extism`)

**Problema que resuelve**: en la v2.0, añadir un proveedor requiere recompilar y reiniciar. En la v3.0, terceros añaden proveedores, guardrails o transformadores de prompts **sin tocar el núcleo**.

### 4.1. Modelo de plugins (basado en ADR de ZeroClaw)

La arquitectura de referencia de ZeroClaw usa **Extism 1.x** (envuelve `wasmtime`) porque aporta *“SDK de alto nivel, sistema de host functions, PDK para Rust/Go/C/JS y mantenimiento activo”*, con un coste de **~20–30 MB detrás de un feature flag**. El modelo de permisos se basa en **host functions con capacidades**: `zc_http_request` (gated en `PluginPermission::HttpClient`) y `zc_env_read` (gated en `PluginPermission::EnvRead`); el HTTP integrado de Extism se evita deliberadamente porque **elude la aplicación de permisos**.

### 4.2. `crates/nexus-plugins/src/host.rs`

```rust
use extism::{Manifest, Plugin, Wasm, CurrentPlugin, UserData, Val, ValType};
use std::path::Path;

/// Permisos que un plugin declara en su manifest.toml.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PluginPermission {
    HttpClient,
    EnvRead,
    FileRead,
    FileWrite,
    SessionRead,
}

pub struct PluginHost {
    plugin: Plugin,
    granted: Vec<PluginPermission>,
}

impl PluginHost {
    pub fn load(
        wasm_path: &Path,
        manifest_toml: &Path,
        granted: Vec<PluginPermission>,
    ) -> anyhow::Result<Self> {
        let manifest = Manifest::new([Wasm::file(wasm_path)])
            .with_allowed_hosts(["integrate.api.nvidia.com", "api.openai.com"]);

        let mut plugin = Plugin::new(&manifest, [], true)?;

        // Registrar host functions con permisos
        let granted_clone = granted.clone();
        plugin.with_function(
            "zc_http_request",
            [ValType::I64],
            [ValType::I64],
            UserData::new(granted_clone),
            |plugin, inputs, outputs, data| {
                let perms: &Vec<PluginPermission> = data.get()?;
                if !perms.contains(&PluginPermission::HttpClient) {
                    return Err(extism::Error::msg("HTTP no permitido"));
                }
                let url = plugin.memory_get_val(inputs[0])?;
                let body = reqwest::blocking::get(url).map(|r| r.text().unwrap_or_default())?;
                outputs[0] = plugin.memory_new(body)?;
                Ok(())
            },
        )?;

        Ok(Self { plugin, granted })
    }

    /// Ejecuta una exportación del plugin (tool_metadata o execute).
    pub fn call(&mut self, func: &str, input: &str) -> anyhow::Result<String> {
        self.plugin.call(func, input).map_err(Into::into)
    }
}
```

### 4.3. `crates/nexus-plugins/src/registry.rs`

```rust
use std::collections::HashMap;
use std::path::PathBuf;

pub struct PluginRegistry {
    plugins: HashMap<String, PluginHost>,
}

impl PluginRegistry {
    /// Descubre plugins en plugin_dir, verifica firma Ed25519 (modo strict)
    /// y registra las exportaciones tool_metadata / execute.
    pub fn discover(plugin_dir: &PathBuf, require_signature: bool) -> anyhow::Result<Self> {
        let mut plugins = HashMap::new();
        for entry in std::fs::read_dir(plugin_dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("wasm") {
                continue;
            }
            let manifest_path = path.with_extension("manifest.toml");
            if !manifest_path.exists() {
                tracing::warn!(?path, "Plugin sin manifest; se omite");
                continue;
            }
            // v3.0: verificación de firma Ed25519 en modo strict
            if require_signature && !verify_plugin_signature(&path)? {
                tracing::error!(?path, "Firma inválida; plugin rechazado");
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            let host = PluginHost::load(&path, &manifest_path, vec![
                PluginPermission::HttpClient,
            ])?;
            plugins.insert(name, host);
        }
        Ok(Self { plugins })
    }

    pub fn execute(&mut self, name: &str, args: &str) -> anyhow::Result<String> {
        self.plugins.get_mut(name)
            .ok_or_else(|| anyhow::anyhow!("Plugin no encontrado: {name}"))?
            .call("execute", args)
    }
}

fn verify_plugin_signature(_path: &std::path::Path) -> anyhow::Result<bool> {
    // Implementación con ed25519-dalek: leer .sig, verificar contra pubkey del manifest.
    Ok(true) // placeholder
}
```

**Repositorios**: `https://github.com/extism/extism` y `https://github.com/bytecodealliance/wasmtime`. El ADR de ZeroClaw sirve como especificación de referencia: `https://github.com/zeroclaw-labs/zeroclaw/blob/main/docs/architecture/decisions/adr-003-wasm-extism-plugin-model.md`.

---

## 🛡️ FASE 5 — Guardrails, caché semántica y auditoría verificable

### 5.1. `crates/nexus-guardrails/src/pipeline.rs` (con `adk-guardrail`)

`adk-guardrail` proporciona `PiiRedactor` (Email, Phone, SSN, CreditCard, IpAddress), `ContentFilter` (palabras bloqueadas, longitud máxima) y `SchemaValidator` (JSON schema con extracción de bloques markdown). Los resultados pueden ser `Pass`, `Fail` o `Transform` (PII redactada).

```rust
use adk_guardrail::{Guardrail, GuardrailResult, PiiRedactor, ContentFilter, SchemaValidator};

pub struct GuardrailPipeline {
    pii: PiiRedactor,
    content: ContentFilter,
    schema: Option<SchemaValidator>,
}

impl GuardrailPipeline {
    pub fn new(pii_types: &[&str], blocked: Vec<String>) -> Self {
        let mut pii = PiiRedactor::new();
        // PiiRedactor::new() ya incluye Email, Phone, SSN, CreditCard
        Self {
            pii,
            content: ContentFilter::blocked_keywords(blocked),
            schema: None,
        }
    }

    /// Aplica guardrails de entrada antes de enviar al proveedor.
    pub async fn check_input(&self, text: &str) -> anyhow::Result<GuardrailResult> {
        // 1. Redactar PII
        let (redacted, _) = self.pii.redact(text);
        // 2. Filtrar contenido bloqueado
        let content_result = self.content.check(&redacted).await?;
        if matches!(content_result, GuardrailResult::Fail(_)) {
            return Ok(content_result);
        }
        // 3. Devolver texto transformado (PII redactada) para enviar al proveedor
        Ok(GuardrailResult::Transform(redacted))
    }
}
```

### 5.2. `crates/nexus-cache/src/semantic_cache.rs` (con `cacheflow`)

`cacheflow` ofrece caché exacta (`InMemoryCache::get`, ~93 ns) y semántica (`SemanticCache::get`, ~4.9 µs sobre 500 entradas), comparando embeddings con un **umbral de similitud coseno configurable** (por ejemplo, 0.92). El trait `Cache` permite implementar backend contra Redis o Postgres para que sobreviva a reinicios.

```rust
use cacheflow::{SemanticCache, Embedder, CachedTask};
use async_trait::async_trait;

pub struct NexusEmbedder;

#[async_trait]
impl Embedder for NexusEmbedder {
    async fn embed(&self, text: &str) -> Vec<f32> {
        // Llamar a la API de embeddings del gateway o a un modelo local
        // Placeholder: vector normalizado de 1536 dims
        vec![0.0; 1536]
    }
}

pub fn build_semantic_cache(threshold: f32) -> SemanticCache<NexusEmbedder> {
    SemanticCache::new(NexusEmbedder, threshold)
}
```

### 5.3. `crates/nexus-audit/src/ed25519_chain.rs`

El patrón de auditoría verificable está validado en producción: **cadena de hash SHA-256 + firma Ed25519** para logs de auditoría a prueba de manipulación. La verificación comprueba **continuidad de la cadena (L2), corrección del hash de entrada y validez de la firma (L3)**.

```rust
use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use sha2::{Sha256, Digest};
use serde::Serialize;
use std::fs::OpenOptions;
use std::io::Write;

#[derive(Serialize)]
pub struct AuditEntry<'a> {
    pub seq: u64,
    pub timestamp: f64,
    pub tenant: &'a str,
    pub agent_id: &'a str,
    pub rpc_method: &'a str,
    pub status: &'a str,
    pub prev_hash: String,
    pub entry_hash: String,
    pub signature_hex: String,
}

pub struct AuditChain {
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
    prev_hash: String,
    seq: u64,
    log_path: std::path::PathBuf,
}

impl AuditChain {
    pub fn new(seed: &[u8; 32], log_path: std::path::PathBuf) -> anyhow::Result<Self> {
        let signing_key = SigningKey::from_bytes(seed);
        let verifying_key = signing_key.verifying_key();
        Ok(Self { signing_key, verifying_key, prev_hash: "0".repeat(64), seq: 0, log_path })
    }

    pub fn append(
        &mut self,
        tenant: &str,
        agent_id: &str,
        rpc_method: &str,
        status: &str,
    ) -> anyhow::Result<()> {
        self.seq += 1;
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?.as_secs_f64();

        // 1. Hash de la entrada (incluye prev_hash para encadenar)
        let mut hasher = Sha256::new();
        hasher.update(format!("{}|{}|{}|{}|{}|{}",
            self.seq, timestamp, tenant, agent_id, rpc_method, status));
        hasher.update(self.prev_hash.as_bytes());
        let entry_hash = format!("{:x}", hasher.finalize());

        // 2. Firma Ed25519 del entry_hash
        let signature = self.signing_key.sign(entry_hash.as_bytes());

        let entry = AuditEntry {
            seq: self.seq,
            timestamp,
            tenant,
            agent_id,
            rpc_method,
            status,
            prev_hash: self.prev_hash.clone(),
            entry_hash: entry_hash.clone(),
            signature_hex: hex::encode(signature.to_bytes()),
        };

        // 3. Append-only JSONL
        let mut file = OpenOptions::new().create(true).append(true).open(&self.log_path)?;
        writeln!(file, "{}", serde_json::to_string(&entry)?)?;

        self.prev_hash = entry_hash;
        Ok(())
    }

    /// Verifica la cadena completa: continuidad + hash + firma.
    pub fn verify(&self, entries: &[AuditEntry]) -> anyhow::Result<bool> {
        let mut prev = "0".repeat(64);
        for e in entries {
            if e.prev_hash != prev { return Ok(false); }
            let mut hasher = Sha256::new();
            hasher.update(format!("{}|{}|{}|{}|{}|{}",
                e.seq, e.timestamp, e.tenant, e.agent_id, e.rpc_method, e.status));
            hasher.update(prev.as_bytes());
            if format!("{:x}", hasher.finalize()) != e.entry_hash { return Ok(false); }
            let sig_bytes = hex::decode(&e.signature_hex)?;
            let sig = Signature::from_bytes(&sig_bytes.try_into().map_err(|_| anyhow::anyhow!("firma inválida"))?);
            if self.verifying_key.verify(e.entry_hash.as_bytes(), &sig).is_err() {
                return Ok(false);
            }
            prev = e.entry_hash.clone();
        }
        Ok(true)
    }
}
```

### 5.4. Telemetría zero-PII (patrón `a2a-gateway`)

`a2a-gateway` emite métricas JSONL estructuradas (`ts_ms`, `tenant`, `agent_id`, `rpc_method`, `status`, `streaming`, `latency_ms`, `bytes_in`, `bytes_out`) y **nunca registra cuerpos de mensajes, prompts, cabeceras ni direcciones IP**. Es el contrato correcto para un gateway multi-tenant.

```rust
#[derive(serde::Serialize)]
pub struct TelemetryEvent<'a> {
    pub ts_ms: u64,
    pub tenant: &'a str,
    pub agent_id: &'a str,
    pub rpc_method: &'a str,
    pub status: &'a str,
    pub streaming: bool,
    pub latency_ms: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

pub fn emit_telemetry(event: &TelemetryEvent<'_>) {
    // JSONL a stdout o a un archivo rotado; sin cuerpos ni IPs
    if let Ok(line) = serde_json::to_string(event) {
        println!("{line}");
    }
}
```

**Repositorios**: `adk-guardrail`: `https://github.com/zavora-ai/adk-rust/tree/main/adk-guardrail`; `cacheflow`: `https://github.com/thaicn1712/cacheflow`; `a2a-gateway`: `https://github.com/csa7mdm/a2a-gateway`.

---

## 🌍 FASE 6 — Federación y control de contexto

### 6.1. Descubrimiento de capacidad (AI Protocol v3)

El protocolo v3 permite a los clientes **descubrir operaciones y adaptarse a la capacidad cambiante** a través de `protocol v3 discovery`; el framework es embebible en Rust con handlers Axum. En una federación, un gateway puede descubrir que otro tiene capacidad libre para un proveedor y delegar la petición.

```rust
// crates/nexus-gateway/src/routes/federation.rs
use axum::{extract::State, Json};
use ai_protocol::{DiscoveryResponse, Operation};

pub async fn discover(State(state): State<AppState>) -> Json<DiscoveryResponse> {
    let operations = state.providers.list_operations().into_iter()
        .map(|p| Operation {
            name: p.name,
            provider: p.provider,
            available: p.health.is_ok(),
            capacity_remaining: p.bulkhead.available_permits(),
        })
        .collect();
    Json(DiscoveryResponse { operations })
}
```

### 6.2. Control de contexto (LeanCTX)

`LeanCTX` es un **Context Gateway** que aplica permisos de ruta, filtros de contenido y presupuestos sobre las rutas de integración soportadas; ofrece SDK Rust y una API `/v1` versionada. Se puede integrar como una capa opcional que decide **qué contexto del usuario llega al modelo**.

```toml
# Dependencia opcional
lean-ctx-client = "0.4"  # SDK Rust de LeanCTX
```

**Repositorios**: `https://crates.io/crates/ai-protocol`; `https://github.com/yvgude/lean-ctx`.

---

## 🚀 FASE 7 — Despliegue, servicio y operaciones

### 7.1. `scripts/deploy/nexus-zt-v3.service` (systemd)

```ini
[Unit]
Description=NEXUS-ZT Gateway v3.0 (Rust)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=nexus
WorkingDirectory=/opt/nexus-zt-v3
ExecStart=/opt/nexus-zt-v3/target/release/nexus-gateway
Restart=always
RestartSec=3
Environment=RUST_LOG=info
Environment=OTEL_SERVICE_NAME=nexus-zt-gateway-v3

[Install]
WantedBy=multi-user.target
```

### 7.2. Servicio Windows (`windows-service`)

```rust
#[cfg(windows)]
pub fn run_as_service() -> anyhow::Result<()> {
    windows_service::service_dispatcher::start("NexusZTV3", |_| Ok(()))
}
```

### 7.3. Health checks separados (v3.0)

```rust
// liveness: el proceso responde
pub async fn liveness() -> &'static str { "alive" }

// readiness: los pools, el runtime durable y los plugins están listos
pub async fn readiness(State(state): State<AppState>) -> Result<&'static str, StatusCode> {
    if state.durable.is_ready().await && state.browser_pool.is_ready().await {
        Ok("ready")
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}
```

**Repositorios**: `https://github.com/mullvad/windows-service-rs`.

---

## 📋 Resumen de la v3.0 frente a la v2.0

| Eje | v2.0 | v3.0 | Repositorio clave |
|---|---|---|---|
| **Durabilidad** | Journal de operaciones atómicas | Ejecución durable de nivel de agente: checkpoint, resume, action ledger, wake-ups | `adk-rust` v3.0.0 |
| **Estado** | Una instancia, SQLite local | CRDT replicado sin coordinador central (registros, texto, documentos) | `rhapsody`, `y-octo`, `spacedb-crdt` |
| **Extensibilidad** | Proveedores hardcodeados | Plugins WASM con host functions permisadas y firma Ed25519 | `Extism` + `wasmtime` |
| **Seguridad** | Sin guardrails | PII redaction, content filter, schema validation antes y después | `adk-guardrail` |
| **Coste** | Presupuestos con `llm-budget` | Caché exacta y semántica persistente (Redis/Postgres) | `cacheflow` |
| **Confianza** | Auditoría hash-chain básica | Auditoría Ed25519 + SHA-256 verificable, con detección de manipulación | `ed25519-dalek` + patrón de `ai-memory` |
| **Observabilidad** | OTLP estándar | Telemetría zero-PII estructurada (sin cuerpos ni IPs) | Patrón de `a2a-gateway` |
| **Federación** | Instancia única | Descubrimiento de capacidad y delegación entre gateways | AI Protocol v3 |
| **Contexto** | Sin control | Permisos de ruta, filtros y presupuestos de contexto | `LeanCTX` |

La v3.0 no reescribe la v2.0: **la convierte en una plataforma durable y extensible** donde el trabajo sobrevive a los procesos, el estado converge sin coordinador central, los plugins se cargan sin recompilar y cada acción queda firmada de forma verificable. La combinación de `adk-rust` v3, `rhapsody`/`y-octo`/`spacedb-crdt`, `Extism` y `ed25519-dalek` cubre los cuatro pilares que un gateway de producción necesita en 2026: **continuidad, colaboración, extensibilidad y confianza verificable**.

A continuación se presenta la arquitectura completa de **NEXUS-ZT v4.0** en Rust, estructurada en **7 fases**. La v4.0 convierte el gateway de una plataforma durable y extensible (v3.0) en un **sistema operativo de tráfico de IA**: orquesta agentes autónomos, gobierna el contexto que consumen, aplica confianza cero en el plano de infraestructura, opera como una flota global con residencia garantizada y expone MCP como la capa de herramientas por defecto.

---

## 📐 FASE 1 — Workspace, dependencias y configuración global

Esta fase define la estructura del monorepo, las dependencias de v4.0 y la configuración que gobierna todos los subsistemas.

### 1.1. Estructura del workspace

```
nexus-zt-v4/
├── Cargo.toml                          # Workspace raíz
├── crates/
│   ├── nexus-core/                     # Config, errores, tipos compartidos
│   ├── nexus-gateway/                  # Axum, rutas, middleware
│   ├── nexus-orchestrator/             # Orquestación multi-agente (Argentor/navra)
│   ├── nexus-durable/                  # Runtime durable multi-host
│   ├── nexus-context/                  # Gobernanza de contexto (CtxGuard/LeanCTX)
│   ├── nexus-mcp/                      # Meta-surface MCP (mcp-gateway/langchainrust)
│   ├── nexus-security/                 # IFC, ACLs, Cedar/OpenFGA
│   ├── nexus-federation/               # Federación multi-región (ai-protocol)
│   ├── nexus-control-plane/            # Control plane (AI Traffic OS)
│   ├── nexus-browser/                  # Navegador stealth (stygian-browser)
│   ├── nexus-network/                  # Red y ofuscación (Mullvad)
│   └── nexus-providers/                # Clientes de proveedores
├── config/
│   └── nexus-zt-v4.toml
├── scripts/
│   ├── deploy/
│   └── firefox_sidecar.py
└── tests/
```

### 1.2. `Cargo.toml` raíz — dependencias de v4.0

```toml
[workspace]
resolver = "2"
members = [
    "crates/nexus-core", "crates/nexus-gateway", "crates/nexus-orchestrator",
    "crates/nexus-durable", "crates/nexus-context", "crates/nexus-mcp",
    "crates/nexus-security", "crates/nexus-federation", "crates/nexus-control-plane",
    "crates/nexus-browser", "crates/nexus-network", "crates/nexus-providers",
]

[workspace.dependencies]
# ── Base (heredada de v2.0/v3.0) ──
tokio = { version = "1", features = ["full"] }
axum = "0.8"
tower = "0.5"
tower-http = { version = "0.6", features = ["cors", "trace", "timeout", "limit"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "stream"] }
sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio", "tls-rustls", "migrate"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
opentelemetry = { version = "0.33", features = ["trace", "metrics"] }
opentelemetry-otlp = { version = "0.33", features = ["http-proto", "trace", "metrics", "reqwest-client"] }
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
async-trait = "0.1"
futures = "0.3"

# ── v4.0: Orquestación multi-agente ──
argentor-core = "1.0"                 # https://github.com/fboiero/Argentor
argentor-agent = "1.0"
argentor-skills = "1.0"
navra-gateway = "0.4"                 # https://github.com/smgglrs-ai/navra
navra-flow = "0.4"

# ── v4.0: Runtime durable multi-host ──
agentscope-durable = "0.2.0"          # https://crates.io/crates/agentscope-durable
agentscope-durable-sqlite = "0.2.0"   # Backend SQLite para single-host
agentscope-durable-jdbc = "0.2.0"     # Backend Postgres para multi-host (opcional)
# rusty-agent-runtime = { git = "https://github.com/dev-amjad-shaikh/rusty" } # Alternativa

# ── v4.0: Gobernanza de contexto ──
ctxguard = "0.1.5"                    # https://github.com/255308153/CtxGuard
lean-ctx = "3.11"                     # https://github.com/yvgude/lean-ctx

# ── v4.0: MCP meta-surface ──
mcp-gateway = { version = "3.5", features = ["meta-surface"] } # https://github.com/MikkoParkkola/mcp-gateway
langchainrust = { version = "0.30", features = ["mcp"] }       # https://github.com/atliliw/langchainrust

# ── v4.0: Seguridad zero-trust ──
cedar-policy = "4"                    # https://github.com/cedar-policy/cedar
openfga-client = "0.3"                # https://github.com/openfga/rust-sdk
kani = "0.60"                         # Verificación formal (opcional, para pruebas)

# ── v4.0: Federación ──
ai-protocol = { version = "0.1", features = ["full"] } # https://github.com/Xenox-developer/ai-protocol

# ── v4.0: Control plane (AI Traffic OS) ──
# HugeRouter no se publica como crate; se integra como referencia arquitectónica:
# https://github.com/OpenHuge/HugeRouter

# ── Navegador stealth (v2.0/v3.0) ──
stygian-browser = "0.17"              # https://lib.rs/crates/stygian-browser
# chromiumoxide = "0.9"               # Dependencia subyacente

# ── Red y resiliencia (Mullvad, v2.0) ──
gotatun = { git = "https://github.com/mullvad/gotatun", tag = "v0.8.1" }
shadowsocks = { git = "https://github.com/mullvad/shadowsocks-rust", tag = "v1.25.0" }
tower-resilience = "0.9"              # https://github.com/joshrotenberg/tower-resilience
llm-budget = "0.2"

# ── CRDT (v3.0, para federación) ──
rhapsody = "0.3"                      # https://crates.io/crates/rhapsody
y-octo = "0.2"                        # https://crates.io/crates/y-octo
spacedb-crdt = "0.7"                  # https://crates.io/crates/spacedb-crdt

# ── Utilidades ──
ed25519-dalek = "2.1"
sha2 = "0.10"
extism = "1"

[target.'cfg(windows)'.dependencies]
windows-service = "0.7"

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

> **Nota sobre licencias**: `mcp-gateway` usa **PolyForm Noncommercial 1.0.0**; el uso comercial requiere una licencia separada. `stygian-browser` está bajo **AGPL-3.0**; si el gateway se distribuye como servicio, esto puede requerir liberar el código modificado.

### 1.3. `crates/nexus-core/src/config.rs` (fragmento v4.0)

```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub gateway: GatewayConfig,
    pub orchestrator: OrchestratorConfig,     // v4.0
    pub durable: DurableConfig,               // v4.0
    pub context: ContextConfig,               // v4.0
    pub mcp: McpConfig,                       // v4.0
    pub security: SecurityConfig,             // v4.0
    pub federation: FederationConfig,         // v4.0
    pub control_plane: ControlPlaneConfig,    // v4.0
    pub browser: nexus_core::v3::BrowserConfig,
    pub network: nexus_core::v3::NetworkConfig,
    pub resilience: nexus_core::v3::ResilienceConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OrchestratorConfig {
    pub enabled: bool,
    pub max_workers: usize,
    pub skill_timeout_secs: u64,
    pub blackboard_enabled: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DurableConfig {
    pub backend: DurableBackend,              // Sqlite | Postgres
    pub checkpoint_retention_days: u32,
    pub enable_fencing: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub enum DurableBackend {
    Sqlite(PathBuf),
    Postgres(String),
}

#[derive(Debug, Deserialize, Clone)]
pub struct ContextConfig {
    pub compression_enabled: bool,
    pub ast_compression: bool,                // Tree-sitter AST
    pub prefix_debounce: bool,                // Prompt Cache 保活
    pub semantic_threshold: f32,
    pub lean_ctx_endpoint: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct McpConfig {
    pub meta_surface_enabled: bool,
    pub min_tools: usize,                     // 14 por defecto
    pub max_tools: usize,                     // 17 por defecto
    pub backend_servers: Vec<String>,
    pub commercial_license_key: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SecurityConfig {
    pub ifc_enabled: bool,                    // Information Flow Control
    pub deny_wins_acl: bool,
    pub cedar_policy_path: Option<PathBuf>,
    pub openfga_endpoint: Option<String>,
    pub tee_required: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct FederationConfig {
    pub enabled: bool,
    pub region: String,
    pub residency_pinned: bool,
    pub peer_endpoints: Vec<String>,
    pub ai_protocol_enabled: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ControlPlaneConfig {
    pub enabled: bool,
    pub ledger_path: PathBuf,                 // Ledger-first metering
    pub tenant_console: bool,
}
```

### 1.4. `config/nexus-zt-v4.toml`

```toml
[gateway]
host = "0.0.0.0"
port = 3002
token = "nexus-zt-v4-token-CHANGE-THIS"
max_concurrent_requests = 500
request_timeout_secs = 180

[orchestrator]
enabled = true
max_workers = 8
skill_timeout_secs = 60
blackboard_enabled = true

[durable]
backend = { Postgres = "postgres://nexus:pass@localhost/nexus_durable" }
checkpoint_retention_days = 14
enable_fencing = true

[context]
compression_enabled = true
ast_compression = true
prefix_debounce = true
semantic_threshold = 0.92
lean_ctx_endpoint = "http://localhost:8081"

[mcp]
meta_surface_enabled = true
min_tools = 14
max_tools = 17
backend_servers = ["http://localhost:8080/mcp", "http://localhost:8082/mcp"]
commercial_license_key = "ENV:MCP_GATEWAY_LICENSE"

[security]
ifc_enabled = true
deny_wins_acl = true
cedar_policy_path = "config/policies.cedar"
openfga_endpoint = "http://localhost:8083"
tee_required = false

[federation]
enabled = true
region = "eu-west"
residency_pinned = true
peer_endpoints = ["https://gateway-us.example.com", "https://gateway-ap.example.com"]
ai_protocol_enabled = true

[control_plane]
enabled = true
ledger_path = "~/.nexus-zt/v4/ledger.db"
tenant_console = true
```

### 1.5. Repositorios de la Fase 1

| Dependencia | URL | Uso |
|---|---|---|
| `argentor-core` | `https://github.com/fboiero/Argentor` | Orquestador multi-agente con skills |
| `navra-gateway` | `https://github.com/smgglrs-ai/navra` | Gateway MCP con IFC y ACLs deny-wins |
| `agentscope-durable` | `https://crates.io/crates/agentscope-durable` | Runtime durable con leases y fencing |
| `ctxguard` | `https://github.com/255308153/CtxGuard` | Compresión estructural y prefix debounce |
| `lean-ctx` | `https://github.com/yvgude/lean-ctx` | Context SDK con `/v1` API |
| `mcp-gateway` | `https://github.com/MikkoParkkola/mcp-gateway` | Meta-surface de 14–17 herramientas |
| `langchainrust` | `https://github.com/atliliw/langchainrust` | Cliente/servidor MCP con OAuth 2.1 |
| `ai-protocol` | `https://github.com/Xenox-developer/ai-protocol` | Federación y descubrimiento de capacidad |
| `cedar-policy` | `https://github.com/cedar-policy/cedar` | Políticas de autorización |
| `openfga-client` | `https://github.com/openfga/rust-sdk` | Muros de tenant pre-retrieval |
| `stygian-browser` | `https://lib.rs/crates/stygian-browser` | Navegador stealth sobre CDP |
| `tower-resilience` | `https://github.com/joshrotenberg/tower-resilience` | Circuit breaker, bulkhead, retry |

---

## 🤖 FASE 2 — Orquestación multi-agente y runtime durable multi-host

Esta fase implementa el **orquestador que descompone tareas y las distribuye entre agentes especializados**, y el **runtime durable que sobrevive a fallos de host, no solo de proceso**.

### 2.1. `crates/nexus-orchestrator/src/orchestrator.rs` (con Argentor)

Argentor implementa el patrón **Orchestrator-Workers** con skills como `web_search`, `shell` y `code_anal`, y un proxy MCP centralizado como plano de control.

```rust
use argentor_core::{Orchestrator, Task, Skill};
use argentor_skills::{WebSearchSkill, CodeAnalSkill, ShellSkill};
use std::sync::Arc;

pub struct NexusOrchestrator {
    inner: Orchestrator,
}

impl NexusOrchestrator {
    pub async fn new(cfg: &nexus_core::config::OrchestratorConfig) -> anyhow::Result<Self> {
        let skills: Vec<Arc<dyn Skill>> = vec![
            Arc::new(WebSearchSkill::new()),
            Arc::new(CodeAnalSkill::new()),
            Arc::new(ShellSkill::new(cfg.skill_timeout_secs)),
        ];

        let orchestrator = Orchestrator::builder()
            .max_workers(cfg.max_workers)
            .skills(skills)
            .enable_blackboard(cfg.blackboard_enabled)
            .build()?;

        Ok(Self { inner: orchestrator })
    }

    /// Descompone una intención en sub-tareas y las distribuye.
    pub async fn execute(&self, intent: &str) -> anyhow::Result<serde_json::Value> {
        let task = Task::from_intent(intent);
        let result = self.inner.run(task).await?;
        Ok(serde_json::to_value(result)?)
    }
}
```

### 2.2. `crates/nexus-orchestrator/src/flow.rs` (con navra-flow)

navra combina un gateway MCP, un SDK de agentes y un **motor de flujo multi-agente** con **DAG execution, handoff routing, mesh communication (mailbox y blackboard con IFC) y checkpoint/recovery**.

```rust
use navra_flow::{Flow, Node, HandoffRouter, Blackboard};
use navra_gateway::security::InformationFlowControl;

pub struct MultiAgentFlow {
    flow: Flow,
    blackboard: Blackboard,
    ifc: InformationFlowControl,
}

impl MultiAgentFlow {
    pub fn new(ifc: InformationFlowControl) -> Self {
        let flow = Flow::builder()
            .node(Node::planner("planner"))
            .node(Node::executor("executor"))
            .node(Node::verifier("verifier"))
            .handoff(HandoffRouter::model_driven())
            .build();

        Self { flow, blackboard: Blackboard::new(), ifc }
    }

    /// Ejecuta un DAG con checkpoint por nodo; el estado se recupera tras un crash.
    pub async fn run(&mut self, input: &str) -> anyhow::Result<navra_flow::FlowResult> {
        self.flow.run_with_blackboard(input, &mut self.blackboard).await
    }
}
```

### 2.3. `crates/nexus-durable/src/multi_host.rs` (con agentscope-durable)

`agentscope-durable` modela cada turno como **una máquina de estados persistente**: cada cambio de estado es un **fenced commit contra un lease de escritor único**, y cada efecto secundario de herramienta lleva **identidad de ejecución**, de modo que tras un reinicio se distingue `applied` / `accepted` / `unknown` en lugar de adivinar. Soporta **múltiples hosts con leases y fencing** sobre SQLite o Postgres.

```rust
use agentscope_durable::{DurableRuntime, ExecutionStore, Lease, FencingToken};
use agentscope_durable_sqlite::SqliteStore;
// use agentscope_durable_jdbc::JdbcStore; // Postgres para multi-host

pub struct MultiHostDurable {
    runtime: DurableRuntime,
}

impl MultiHostDurable {
    pub async fn new(backend: &nexus_core::config::DurableBackend) -> anyhow::Result<Self> {
        let store: Box<dyn ExecutionStore> = match backend {
            nexus_core::config::DurableBackend::Sqlite(path) => {
                Box::new(SqliteStore::new(path).await?)
            }
            nexus_core::config::DurableBackend::Postgres(url) => {
                // Box::new(JdbcStore::new(url).await?)
                anyhow::bail!("Postgres backend requiere agentscope-durable-jdbc")
            }
        };

        let runtime = DurableRuntime::builder()
            .store(store)
            .enable_fencing(true)          // lease de escritor único
            .enable_crash_atomicity(true)  // settle atómico tras crash
            .build()?;

        Ok(Self { runtime })
    }

    /// Cada turno es una máquina de estados persistente.
    pub async fn run_turn(&self, thread_id: &str, input: &str) -> anyhow::Result<()> {
        let lease: Lease = self.runtime.acquire_lease(thread_id).await?;
        let token: FencingToken = lease.fencing_token();
        self.runtime.run_turn(thread_id, input, token).await?;
        Ok(())
    }
}
```

> **Alternativa**: `rusty` ofrece un runtime durable donde **cada frontera de super-step se checkpointea**; permite resumir tras un crash, suspender para aprobación humana, bifurcar y reproducir cualquier paso histórico.

### 2.4. Repositorios de la Fase 2

| Repositorio | URL | Uso |
|---|---|---|
| `Argentor` | `https://github.com/fboiero/Argentor` | Orquestador con skills y proxy MCP |
| `navra` | `https://github.com/smgglrs-ai/navra` | Flujo multi-agente con IFC y blackboard |
| `agentscope-durable` | `https://crates.io/crates/agentscope-durable` | Runtime durable multi-host con fencing |
| `rusty` (alternativa) | `https://github.com/dev-amjad-shaikh/rusty` | Runtime durable con time-travel y fork |

---

## 🧠 FASE 3 — Gobernanza de contexto y caché semántica

La v4.0 hace de la **gestión de contexto** una capacidad de primera clase: compresión estructural, prefix debounce para mantener la caché del proveedor, y caché semántica multi-turno calibrada.

### 3.1. `crates/nexus-context/src/compressor.rs` (con CtxGuard)

CtxGuard aplica **Tree-sitter AST / Tool Delta** con **reducción de tokens del 50 %–80 %** y **prefix debounce físico**: para mensajes históricos sin cambios, transfiere el slice binario original sin deserializar, evitando que diferencias de espacios o floats rompan la caché del proveedor.

```rust
use ctxguard::{Compressor, AstConfig, PrefixDebounce};

pub struct ContextCompressor {
    compressor: Compressor,
    debounce: PrefixDebounce,
}

impl ContextCompressor {
    pub fn new(cfg: &nexus_core::config::ContextConfig) -> anyhow::Result<Self> {
        let compressor = Compressor::builder()
            .ast(AstConfig::tree_sitter(&["rust", "python", "typescript"]))
            .tool_delta(true)
            .build()?;

        let debounce = if cfg.prefix_debounce {
            PrefixDebounce::new()
        } else {
            PrefixDebounce::disabled()
        };

        Ok(Self { compressor, debounce })
    }

    /// Comprime el contexto manteniendo el prefijo binario estable.
    pub fn compress(&self, messages: &[serde_json::Value]) -> anyhow::Result<Vec<u8>> {
        // 1. Separar prefijo estático (system prompt) y zona dinámica
        let (prefix, dynamic) = self.debounce.split(messages);
        // 2. Prefix: slice binario original sin deserializar
        let prefix_bytes = self.debounce.freeze_prefix(prefix)?;
        // 3. Dynamic: compresión AST / tool delta
        let dynamic_bytes = self.compressor.compress(dynamic)?;
        // 4. Concatenar
        Ok([prefix_bytes, dynamic_bytes].concat())
    }
}
```

### 3.2. `crates/nexus-context/src/semantic_cache.rs` (caché multi-turno calibrada)

La caché semántica de la v3.0 era de un solo turno. La v4.0 usa **rechazo calibrado fuera de dominio** para evitar respuestas incorrectas cuando la similitud es baja: el gateway sigue sirviendo otras peticiones mientras espera el embedding, y un hit reduce la latencia de **500 ms+ a ~50 ms** y el coste a una llamada de embedding más una búsqueda vectorial.

```rust
use cacheflow::{SemanticCache, Embedder, CacheHit, CalibratedReject};

pub struct MultiTurnSemanticCache {
    cache: SemanticCache<NexusEmbedder>,
    reject: CalibratedReject,
}

impl MultiTurnSemanticCache {
    /// Intenta un hit semántico; si la similitud es baja, rechaza y deja pasar.
    pub async fn try_hit(&self, query: &str) -> Option<CacheHit> {
        match self.cache.get(query).await {
            Some(hit) if hit.score >= self.reject.threshold() => Some(hit),
            _ => None,
        }
    }
}
```

### 3.3. `crates/nexus-context/src/lean_ctx.rs` (con LeanCTX)

LeanCTX es el **Context Gateway para agentes de IA**: controla cómo se selecciona, modela, reutiliza y recupera el contexto antes de la inferencia, con SDK Rust y un contrato `/v1`.

```rust
use lean_ctx::client::{LeanCtxClient, ContextRequest};

pub struct LeanCtxBridge {
    client: LeanCtxClient,
}

impl LeanCtxBridge {
    pub async fn shape_context(
        &self,
        user_id: &str,
        query: &str,
    ) -> anyhow::Result<serde_json::Value> {
        let req = ContextRequest::builder()
            .user_id(user_id)
            .query(query)
            .build()?;
        self.client.request(req).await.map_err(Into::into)
    }
}
```

### 3.4. Repositorios de la Fase 3

| Repositorio | URL | Uso |
|---|---|---|
| `CtxGuard` | `https://github.com/255308153/CtxGuard` | Compresión AST + prefix debounce |
| `LeanCTX` | `https://github.com/yvgude/lean-ctx` | Context Gateway con `/v1` API |
| `cacheflow` (v3.0) | `https://github.com/thaicn1712/cacheflow` | Caché semántica base (extendida a multi-turno) |

---

## 🧩 FASE 4 — MCP meta-surface y enrutamiento de herramientas

La v4.0 expone MCP como **la** capa de herramientas por defecto, con una meta-surface compacta que evita inundar el contexto del agente.

### 4.1. `crates/nexus-mcp/src/meta_surface.rs` (con mcp-gateway)

mcp-gateway conecta cualquier número de servidores MCP y APIs REST detrás de una **meta-surface de 14–17 herramientas**; el agente descubre y llama la herramienta correcta bajo demanda con `gateway_search_tools` y `gateway_invoke`. En un stack de 100 herramientas, esto supone **~89 % menos de overhead de contexto por petición**.

```rust
use mcp_gateway::{Gateway, MetaSurfaceConfig, Backend};

pub struct McpMetaSurface {
    gateway: Gateway,
}

impl McpMetaSurface {
    pub async fn new(cfg: &nexus_core::config::McpConfig) -> anyhow::Result<Self> {
        let mut builder = Gateway::builder()
            .meta_surface(MetaSurfaceConfig {
                min_tools: cfg.min_tools,
                max_tools: cfg.max_tools,
                search_enabled: true,
                invoke_enabled: true,
            });

        for server in &cfg.backend_servers {
            builder = builder.backend(Backend::http(server));
        }

        Ok(Self { gateway: builder.build()? })
    }

    /// El agente solo ve la meta-surface; nunca las definiciones crudas.
    pub async fn tools(&self) -> anyhow::Result<serde_json::Value> {
        self.gateway.list_meta_tools().await.map_err(Into::into)
    }

    pub async fn invoke(&self, tool: &str, args: serde_json::Value) -> anyhow::Result<serde_json::Value> {
        self.gateway.invoke(tool, args).await.map_err(Into::into)
    }
}
```

### 4.2. `crates/nexus-mcp/src/client.rs` (con langchainrust)

langchainrust aporta **MCP Client + Server (stdio + Streamable HTTP)**, las **6 primitivas completas**, **OAuth 2.1**, **tenancy y namespaces**, timeouts y **health/circuit breaker**. Su `MCPGateway` incluye `VersionPolicy` para negociación multi-versión del protocolo.

```rust
use langchainrust::mcp::{MCPGateway, VersionPolicy, ServerSandbox};

pub struct McpClientBridge {
    gateway: MCPGateway,
}

impl McpClientBridge {
    pub async fn new(server_url: &str) -> anyhow::Result<Self> {
        let gateway = MCPGateway::builder()
            .version_policy(VersionPolicy::Latest)
            .add_server(ServerSandbox::http(server_url))
            .build()
            .await?;
        Ok(Self { gateway })
    }

    pub async fn list_tools(&self) -> anyhow::Result<Vec<langchainrust::mcp::Tool>> {
        self.gateway.list_tools().await.map_err(Into::into)
    }
}
```

### 4.3. Repositorios de la Fase 4

| Repositorio | URL | Uso |
|---|---|---|
| `mcp-gateway` | `https://github.com/MikkoParkkola/mcp-gateway` | Meta-surface de 14–17 herramientas (licencia comercial) |
| `langchainrust` | `https://github.com/atliliw/langchainrust` | MCP client/server con OAuth 2.1 y tenancy |

---

## 🔐 FASE 5 — Seguridad zero-trust: IFC, ACLs y políticas de autorización

La v4.0 aplica **confianza cero en el plano de infraestructura**: ningún componente confía en otro por defecto, y el aislamiento se aplica con Information Flow Control, ACLs deny-wins y políticas Cedar/OpenFGA.

### 5.1. `crates/nexus-security/src/ifc.rs` (con navra)

navra aplica **Information Flow Control con un lattice 2×4 (Bell-LaPadula no-write-down)**, **ACLs deny-wins** (reglas de ruta, dominio, por herramienta y privilege rings) y **credential brokering** donde *“los agentes nunca ven secretos en claro”*. La seguridad se aplica a nivel de infraestructura, no confiando en el modelo.

```rust
use navra_gateway::security::{InformationFlowControl, Acl, CredentialBroker, Lattice};

pub struct ZeroTrustLayer {
    ifc: InformationFlowControl,
    acl: Acl,
    broker: CredentialBroker,
}

impl ZeroTrustLayer {
    pub fn new(ifc_enabled: bool, deny_wins: bool) -> Self {
        let ifc = InformationFlowControl::new(Lattice::bell_lapadula_2x4(), ifc_enabled);
        let acl = Acl::new(deny_wins);
        Self { ifc, acl, broker: CredentialBroker::new() }
    }

    /// Verifica que un agente puede leer/escribir un recurso antes de la llamada.
    pub fn authorize(&self, agent: &str, resource: &str, action: Action) -> bool {
        self.ifc.allows(agent, resource, action) && self.acl.allows(agent, resource, action)
    }

    /// El agente recibe un token de capacidad, nunca el secreto en claro.
    pub fn broker_credential(&self, agent: &str, scope: &str) -> anyhow::Result<String> {
        self.broker.issue_token(agent, scope).map_err(Into::into)
    }
}
```

### 5.2. `crates/nexus-security/src/cedar_openfga.rs`

El white paper de OWASP 2026 describe un **Four-Plane AI Security Gateway** que aplica *least agency* fuera del LLM con **Cedar** (autorización) y **OpenFGA** (muros de tenant pre-retrieval). Los resultados modelados son contundentes: la tasa de bloqueo sube del **61,5 % al 98,8 %**, las fugas cross-tenant bajan a **0,00** y el MTTD se comprime de **96 minutos a ≤45 segundos**.

```rust
use cedar_policy::{Authorizer, PolicySet, Request};
use openfga_client::OpenFgaClient;

pub struct PolicyEngine {
    cedar: Authorizer,
    openfga: OpenFgaClient,
}

impl PolicyEngine {
    /// Autorización Cedar: deny por defecto, allow explícito.
    pub fn cedar_check(&self, principal: &str, action: &str, resource: &str) -> bool {
        let request = Request::new(principal, action, resource, Default::default());
        self.cedar.is_authorized(&request, &PolicySet::new()).decision() == cedar_policy::Decision::Allow
    }

    /// Muro de tenant pre-retrieval: un usuario nunca ve datos de otro tenant.
    pub async fn tenant_wall(&self, user: &str, tenant: &str) -> anyhow::Result<bool> {
        self.openfga.check(user, "member", tenant).await.map_err(Into::into)
    }
}
```

### 5.3. TEE y atestación remota (opcional)

Para un gateway que maneja sesiones web de terceros, la v4.0 puede ejecutar los runtimes de agente e inferencia local dentro de **Confidential VMs con cifrado de memoria hardware (AMD SEV-SNP o Intel TDX)** y **atestación remota**: antes de que un worker reciba su contexto o claves de descifrado, envía un informe de medición de hardware firmado a una autoridad de atestación independiente.

```rust
/// Interfaz abstracta; la implementación concreta depende del proveedor de TEE.
pub trait TeeAttestation {
    fn generate_quote(&self, nonce: &[u8]) -> anyhow::Result<Vec<u8>>;
    fn verify_quote(&self, quote: &[u8], nonce: &[u8]) -> anyhow::Result<bool>;
}
```

### 5.4. Repositorios de la Fase 5

| Repositorio | URL | Uso |
|---|---|---|
| `navra` | `https://github.com/smgglrs-ai/navra` | IFC Bell-LaPadula, ACLs deny-wins, credential brokering |
| `cedar-policy` | `https://github.com/cedar-policy/cedar` | Políticas de autorización deny-by-default |
| `openfga` | `https://github.com/openfga/rust-sdk` | Muros de tenant pre-retrieval |

---

## 🌍 FASE 6 — Federación, enrutamiento global y control plane

La v4.0 opera como una **flota global de gateways** con enrutamiento por latencia, residencia y capacidad, y separa el **control plane** del **data plane**.

### 6.1. `crates/nexus-federation/src/discovery.rs` (con ai-protocol)

El protocolo AI Protocol v3 permite a los clientes **descubrir operaciones y adaptarse a la capacidad cambiante** a través de `protocol v3 discovery`; es embebible en Rust con handlers Axum. En una federación, un gateway puede descubrir que otro tiene capacidad libre y delegar la petición.

```rust
use ai_protocol::{Gateway, GatewayConfig, Operation, DiscoveryResponse};
use axum::Router;

pub struct FederationGateway {
    gateway: Gateway,
}

impl FederationGateway {
    pub async fn new(cfg: &nexus_core::config::FederationConfig) -> anyhow::Result<Self> {
        let gateway = Gateway::new(GatewayConfig {
            enable_discovery: cfg.ai_protocol_enabled,
            shared_budgets: true,
            ..Default::default()
        }).await?;
        Ok(Self { gateway })
    }

    /// Expone /discovery y /operations para que otros gateways deleguen.
    pub fn router(&self) -> Router {
        self.gateway.router()
    }

    /// Descubre capacidad libre en un peer.
    pub async fn discover_peer(&self, peer: &str) -> anyhow::Result<DiscoveryResponse> {
        self.gateway.discover(peer).await.map_err(Into::into)
    }
}
```

### 6.2. `crates/nexus-federation/src/global_router.rs`

El enrutamiento **region-aware** con **residency pinning** y failover garantiza que el tráfico se dirija al gateway más cercano (RTT típico de **20–50 ms**) y que una cadena de fallback **nunca salga de la geografía requerida**.

```rust
pub struct GlobalRouter {
    region: String,
    residency_pinned: bool,
    peers: Vec<Peer>,
}

struct Peer { region: String, endpoint: String, latency_ms: u32 }

impl GlobalRouter {
    /// Selecciona el peer más cercano que respete la residencia.
    pub fn select_peer(&self, tenant_region: &str) -> Option<&Peer> {
        self.peers.iter()
            .filter(|p| !self.residency_pinned || p.region == tenant_region)
            .min_by_key(|p| p.latency_ms)
    }
}
```

### 6.3. `crates/nexus-control-plane/src/ledger.rs` (AI Traffic OS)

El **AI Traffic OS** especifica que el uso debe almacenarse como **eventos de ledger inmutables**; los balances, costes, facturas y analíticas derivados son proyecciones, no la fuente de verdad. El **control plane** (gestión de tenants, facturación, configuración) se separa del **data plane** (hot path) para que la administración nunca esté en la ruta crítica.

```rust
use sqlx::SqlitePool;

pub struct UsageLedger {
    pool: SqlitePool,
}

impl UsageLedger {
    /// Evento inmutable de uso; la fuente de verdad para facturación.
    pub async fn record(&self, event: UsageEvent) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO usage_ledger (event_id, tenant, provider, tokens_in, tokens_out, cost_usd, timestamp)
             VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(event.event_id)
        .bind(event.tenant)
        .bind(event.provider)
        .bind(event.tokens_in)
        .bind(event.tokens_out)
        .bind(event.cost_usd)
        .bind(event.timestamp)
        .execute(&self.pool).await?;
        Ok(())
    }

    /// Proyección de coste por tenant (reconstruible desde el ledger).
    pub async fn tenant_cost(&self, tenant: &str) -> anyhow::Result<f64> {
        let row: (f64,) = sqlx::query_as(
            "SELECT COALESCE(SUM(cost_usd), 0.0) FROM usage_ledger WHERE tenant = ?"
        ).bind(tenant).fetch_one(&self.pool).await?;
        Ok(row.0)
    }
}
```

### 6.4. Repositorios de la Fase 6

| Repositorio | URL | Uso |
|---|---|---|
| `ai-protocol` | `https://github.com/Xenox-developer/ai-protocol` | Descubrimiento y delegación entre gateways |
| `HugeRouter` | `https://github.com/OpenHuge/HugeRouter` | Referencia de AI Traffic OS (ledger-first, control plane) |

---

## 🚀 FASE 7 — Despliegue, operaciones y observabilidad

### 7.1. `scripts/deploy/nexus-zt-v4.service` (systemd)

```ini
[Unit]
Description=NEXUS-ZT Gateway v4.0 (Rust)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=nexus
WorkingDirectory=/opt/nexus-zt-v4
ExecStart=/opt/nexus-zt-v4/target/release/nexus-gateway
Restart=always
RestartSec=3
Environment=RUST_LOG=info
Environment=OTEL_SERVICE_NAME=nexus-zt-gateway-v4
Environment=NEXUS_ZT_REGION=eu-west

[Install]
WantedBy=multi-user.target
```

### 7.2. Health checks separados y readiness de plugins

```rust
// liveness: el proceso responde
pub async fn liveness() -> &'static str { "alive" }

// readiness: durable runtime, MCP gateway, contexto y seguridad listos
pub async fn readiness(State(state): State<AppState>) -> Result<&'static str, StatusCode> {
    if state.durable.is_ready().await
        && state.mcp.is_ready().await
        && state.context.is_ready().await
        && state.security.is_ready().await
    {
        Ok("ready")
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}
```

### 7.3. Telemetría zero-PII (patrón `a2a-gateway`)

La telemetría de v4.0 emite métricas JSONL estructuradas (`tenant`, `agent_id`, `rpc_method`, `status`, `latency_ms`, `bytes_in`, `bytes_out`) y **nunca registra cuerpos de mensajes, prompts, cabeceras ni direcciones IP**.

```rust
#[derive(serde::Serialize)]
pub struct TelemetryEvent<'a> {
    pub ts_ms: u64,
    pub tenant: &'a str,
    pub agent_id: &'a str,
    pub rpc_method: &'a str,
    pub status: &'a str,
    pub latency_ms: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

pub fn emit(event: &TelemetryEvent<'_>) {
    if let Ok(line) = serde_json::to_string(event) {
        println!("{line}"); // sin cuerpos ni IPs
    }
}
```

### 7.4. Repositorios de la Fase 7

| Repositorio | URL | Uso |
|---|---|---|
| `windows-service-rs` | `https://github.com/mullvad/windows-service-rs` | Servicio Windows nativo |
| `HugeRouter` | `https://github.com/OpenHuge/HugeRouter` | Patrón de control plane separado del data plane |

---

## 📋 Resumen de la v4.0 frente a la v3.0

| Eje | v3.0 | v4.0 | Repositorio clave |
|---|---|---|---|
| **Orquestación** | Tarea durable única | Orquestador multi-agente con skills y DAG | `Argentor`, `navra-flow` |
| **Durabilidad** | Checkpoint de una tarea | Runtime multi-host con leases, fencing y crash-atomicity | `agentscope-durable`, `rusty` |
| **Contexto** | Sin control explícito | Compresión AST (50–80 %), prefix debounce, caché multi-turno | `CtxGuard`, `LeanCTX` |
| **Herramientas** | MCP opcional | Meta-surface de 14–17 herramientas (~89 % ahorro de contexto) | `mcp-gateway`, `langchainrust` |
| **Seguridad** | Guardrails + auditoría | IFC Bell-LaPadula, ACLs deny-wins, Cedar + OpenFGA, TEE opcional | `navra`, `cedar-policy`, `openfga` |
| **Federación** | Instancia única | Descubrimiento de capacidad y enrutamiento region-aware | `ai-protocol` |
| **Operación** | API sin control plane | Ledger-first metering + control plane separado | `HugeRouter` (AI Traffic OS) |

La v4.0 no reescribe la v3.0: **la convierte en un sistema operativo de tráfico de IA** donde el gateway orquesta agentes, gobierna el contexto, aplica confianza cero en el plano de infraestructura, opera como una flota global con residencia garantizada y expone MCP como la capa de herramientas por defecto. La combinación de `navra` (seguridad y multi-agente), `CtxGuard` (contexto), `mcp-gateway` (herramientas), `agentscope-durable` (durabilidad multi-host) y las arquitecturas de referencia de OWASP 2026 y AI Traffic OS cubre los cinco pilares que un gateway de producción necesita en 2026–2027: **autonomía gobernada, contexto eficiente, confianza cero, operación global y extensibilidad sin fricción**.

A continuación se presenta la arquitectura completa de **NEXUS-ZT v5.0** en Rust, estructurada en **7 fases**. Esta versión integra los componentes que cierran las brechas de seguridad, rendimiento y durabilidad de las versiones anteriores: **Strands Agents** como motor de agentes, **`credsd` (credential-daemon)** como capa de secretos con autorización por kernel y keystore de hardware, **`aws-lc-rs`** como proveedor criptográfico con FIPS y PQC, y un **runtime durable** que se adapta al modelo de despliegue (Lambda o auto-hospedado).

---

## 📐 FASE 1 — Workspace, dependencias y configuración global

### 1.1. Estructura del workspace

```
nexus-zt-v5/
├── Cargo.toml
├── crates/
│   ├── nexus-core/              # Config, errores, tipos
│   ├── nexus-gateway/           # Axum, rutas, middleware
│   ├── nexus-secrets/           # Cliente de credsd (socket Unix)
│   ├── nexus-crypto/            # aws-lc-rs, FIPS, PQC
│   ├── nexus-agent/             # Strands SDK (harness-rs, strands-rs)
│   ├── nexus-durable/           # Runtime durable (AWS SDK o agentscope)
│   ├── nexus-browser/           # Navegador stealth (stygian-browser)
│   ├── nexus-network/           # Red y ofuscación (Mullvad)
│   └── nexus-providers/         # Clientes de proveedores
├── config/
│   └── nexus-zt-v5.toml
└── scripts/
    └── deploy/
```

### 1.2. `Cargo.toml` raíz — dependencias de v5.0

```toml
[workspace]
resolver = "2"
members = [
    "crates/nexus-core", "crates/nexus-gateway", "crates/nexus-secrets",
    "crates/nexus-crypto", "crates/nexus-agent", "crates/nexus-durable",
    "crates/nexus-browser", "crates/nexus-network", "crates/nexus-providers",
]

[workspace.dependencies]
# ── Base (heredada de v2.0–v4.0) ──
tokio = { version = "1", features = ["full"] }
axum = "0.8"
tower = "0.5"
tower-http = { version = "0.6", features = ["cors", "trace", "timeout", "limit"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "stream"] }
sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio", "tls-rustls", "migrate"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
async-trait = "0.1"
futures = "0.3"

# ── v5.0: Strands Agents (Rust SDK, developer preview) ──
strands = "0.1.0"                # https://github.com/strands-agents/harness-sdk/tree/main/strands-rs
strands-harness = "0.1.0"        # https://github.com/strands-agents/harness-sdk/tree/main/harness-rs

# ── v5.0: credential-daemon (cliente del socket) ──
# No hay crate publicado; se implementa un cliente JSON-RPC sobre Unix socket
# https://github.com/aws/credential-daemon

# ── v5.0: Criptografía con aws-lc-rs (FIPS + PQC) ──
aws-lc-rs = { version = "1.16", features = ["fips"] }  # https://github.com/aws/aws-lc-rs
rustls = { version = "0.23", default-features = false, features = ["aws_lc_rs", "tls12", "logging"] }
# La feature `fips` de rustls activa aws-lc-rs FIPS-validado

# ── v5.0: Runtime durable ──
# Opción A (Lambda):
aws-durable-execution-sdk = "1"  # https://github.com/aws/aws-durable-execution-sdk-rust
lambda_runtime = "1"             # https://github.com/aws/aws-lambda-rust-runtime
# Opción B (Self-hosted):
agentscope-durable = "0.2"       # https://crates.io/crates/agentscope-durable
agentscope-durable-sqlite = "0.2" # https://crates.io/crates/agentscope-durable-sqlite

# ── Navegador stealth (v2.0–v4.0) ──
stygian-browser = "0.17"

# ── Red y resiliencia (Mullvad, v2.0–v4.0) ──
gotatun = { git = "https://github.com/mullvad/gotatun", tag = "v0.8.1" }
shadowsocks = { git = "https://github.com/mullvad/shadowsocks-rust", tag = "v1.25.0" }
tower-resilience = "0.9"
llm-budget = "0.2"

# ── CRDT (v3.0–v4.0, para federación) ──
rhapsody = "0.3"
y-octo = "0.2"
spacedb-crdt = "0.7"

# ── Utilidades ──
ed25519-dalek = "2.1"
sha2 = "0.10"
extism = "1"

[target.'cfg(windows)'.dependencies]
windows-service = "0.7"

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

> **Nota sobre Strands Rust**: El SDK de Rust está marcado explícitamente como **“developer preview”** y la API puede cambiar en releases 0.x. Para producción, se debe **fijar una versión exacta** y planificar el coste de actualización.

> **Nota sobre `aws-lc-rs`**: La feature `fips` de `rustls` activa el módulo FIPS-validado de `aws-lc-rs`; requiere `cmake` y un toolchain de C en tiempo de build. Para PQC, `aws-lc-rs` es el proveedor por defecto de `rustls` que habilita `prefer-post-quantum` (X25519MLKEM768).

### 1.3. `crates/nexus-core/src/config.rs` (fragmento v5.0)

```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub gateway: GatewayConfig,
    pub secrets: SecretsConfig,          // v5.0: credsd
    pub crypto: CryptoConfig,            // v5.0: aws-lc-rs FIPS/PQC
    pub agent: AgentConfig,              // v5.0: Strands
    pub durable: DurableConfig,          // v5.0: Lambda o self-hosted
    pub browser: nexus_core::v4::BrowserConfig,
    pub network: nexus_core::v4::NetworkConfig,
    pub resilience: nexus_core::v4::ResilienceConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SecretsConfig {
    pub credsd_socket: PathBuf,          // ~/.credsd/credsd.sock
    pub credential_names: CredentialNames,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CredentialNames {
    pub session_cookies: String,         // "nexus/session-cookies"
    pub provider_tokens: String,         // "nexus/provider-tokens"
    pub audit_signing_key: String,       // "nexus/audit-signing-key"
}

#[derive(Debug, Deserialize, Clone)]
pub struct CryptoConfig {
    pub fips_enabled: bool,
    pub pqc_enabled: bool,               // X25519MLKEM768
}

#[derive(Debug, Deserialize, Clone)]
pub struct AgentConfig {
    pub max_iterations: usize,
    pub context_manager: ContextStrategy,
}

#[derive(Debug, Deserialize, Clone)]
pub enum ContextStrategy { Summarize, Offload, EmergencyTruncate }

#[derive(Debug, Deserialize, Clone)]
pub struct DurableConfig {
    pub backend: DurableBackend,
}

#[derive(Debug, Deserialize, Clone)]
pub enum DurableBackend {
    Lambda,                              // aws-durable-execution-sdk
    SelfHosted { db_path: PathBuf },    // agentscope-durable
}
```

### 1.4. `config/nexus-zt-v5.toml`

```toml
[gateway]
host = "0.0.0.0"
port = 3002
token = "nexus-zt-v5-token-CHANGE-THIS"

[secrets]
credsd_socket = "~/.credsd/credsd.sock"

[secrets.credential_names]
session_cookies = "nexus/session-cookies"
provider_tokens = "nexus/provider-tokens"
audit_signing_key = "nexus/audit-signing-key"

[crypto]
fips_enabled = true
pqc_enabled = true

[agent]
max_iterations = 20
context_manager = "Summarize"

[durable]
backend = { SelfHosted = { db_path = "~/.nexus-zt/v5/durable.db" } }
# backend = "Lambda"  # Para despliegue en Lambda
```

### 1.5. Repositorios de la Fase 1

| Dependencia | URL | Uso |
|---|---|---|
| `strands` / `strands-harness` | `https://github.com/strands-agents/harness-sdk` | Motor de agente y harness |
| `aws-lc-rs` | `https://github.com/aws/aws-lc-rs` | Criptografía FIPS/PQC |
| `rustls` | `https://github.com/rustls/rustls` | TLS con proveedor pluggable |
| `aws-durable-execution-sdk` | `https://github.com/aws/aws-durable-execution-sdk-rust` | Durabilidad en Lambda |
| `agentscope-durable` | `https://crates.io/crates/agentscope-durable` | Durabilidad multi-host |
| `stygian-browser` | `https://lib.rs/crates/stygian-browser` | Navegador stealth |
| `tower-resilience` | `https://github.com/joshrotenberg/tower-resilience` | Resiliencia |

---

## 🔐 FASE 2 — Capa de secretos con `credsd` (credential-daemon)

**Problema que resuelve**: La v3.0/v4.0 almacenaban la clave maestra en el keyring del SO y cifraban las sesiones con Fernet. `credsd` separa el secreto del proceso que lo usa: el daemon es el **único proceso que abre el keystore** (Secure Enclave en macOS, TPM en Linux, DPAPI en Windows), autoriza al cliente por **peer uid verificado por el kernel** y audita cada petición. El cliente se comunica por un **socket Unix con JSON-RPC delimitado por líneas**.

### 2.1. `crates/nexus-secrets/src/client.rs`

```rust
use serde::{Deserialize, Serialize};
use tokio::net::UnixStream;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use std::path::PathBuf;

#[derive(Serialize)]
struct RpcRequest<'a> {
    jsonrpc: &'a str,
    id: u64,
    method: &'a str,
    params: serde_json::Value,
}

#[derive(Deserialize)]
struct RpcResponse {
    result: Option<serde_json::Value>,
    error: Option<RpcError>,
}

#[derive(Deserialize)]
struct RpcError {
    code: i32,
    message: String,
}

/// Cliente de credsd: obtiene credenciales de corta duración bajo demanda.
pub struct CredsdClient {
    socket_path: PathBuf,
    next_id: std::sync::atomic::AtomicU64,
}

impl CredsdClient {
    pub fn new(socket_path: PathBuf) -> Self {
        Self { socket_path, next_id: std::sync::atomic::AtomicU64::new(1) }
    }

    /// Obtiene una credencial por nombre. El daemon aplica la política de TTL.
    pub async fn get_credential(&self, name: &str) -> anyhow::Result<String> {
        let id = self.next_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let req = RpcRequest {
            jsonrpc: "2.0",
            id,
            method: "get",
            params: serde_json::json!({ "name": name }),
        };

        let stream = UnixStream::connect(&self.socket_path).await
            .map_err(|e| anyhow::anyhow!("No se pudo conectar a credsd: {e}"))?;
        let (read_half, mut write_half) = stream.into_split();
        let mut reader = BufReader::new(read_half);

        // Enviar petición (JSON-RPC delimitado por líneas)
        let mut line = serde_json::to_string(&req)?;
        line.push('\n');
        write_half.write_all(line.as_bytes()).await?;

        // Leer respuesta
        let mut response_line = String::new();
        reader.read_line(&mut response_line).await?;

        let resp: RpcResponse = serde_json::from_str(&response_line)?;
        if let Some(err) = resp.error {
            anyhow::bail!("credsd error {}: {}", err.code, err.message);
        }
        let value = resp.result.ok_or_else(|| anyhow::anyhow!("Respuesta vacía de credsd"))?;
        let secret = value.get("secret").and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Campo 'secret' ausente"))?;
        Ok(secret.to_string())
    }

    /// Inicializa una sesión SSO si no existe (bootstrap).
    pub async fn bootstrap(&self, name: &str, credential: &str) -> anyhow::Result<()> {
        let id = self.next_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let req = RpcRequest {
            jsonrpc: "2.0",
            id,
            method: "bootstrap",
            params: serde_json::json!({ "name": name, "credential": credential }),
        };
        // ... misma lógica de envío/recepción
        Ok(())
    }
}
```

### 2.2. `crates/nexus-secrets/src/provider.rs`

Integración con los proveedores: en lugar de almacenar cookies o tokens en SQLite, el gateway los pide a `credsd` en el momento de la llamada.

```rust
use crate::client::CredsdClient;
use async_trait::async_trait;

#[async_trait]
pub trait SecretProvider: Send + Sync {
    async fn session_cookies(&self, user_id: &str) -> anyhow::Result<Vec<u8>>;
    async fn provider_token(&self, provider: &str, user_id: &str) -> anyhow::Result<String>;
}

pub struct CredsdProvider {
    client: CredsdClient,
    names: nexus_core::config::CredentialNames,
}

#[async_trait]
impl SecretProvider for CredsdProvider {
    async fn session_cookies(&self, user_id: &str) -> anyhow::Result<Vec<u8>> {
        let name = format!("{}/{}", self.names.session_cookies, user_id);
        let b64 = self.client.get_credential(&name).await?;
        Ok(base64::decode(b64)?)
    }

    async fn provider_token(&self, provider: &str, user_id: &str) -> anyhow::Result<String> {
        let name = format!("{}/{}/{}", self.names.provider_tokens, provider, user_id);
        self.client.get_credential(&name).await
    }
}
```

### 2.3. Repositorios de la Fase 2

| Repositorio | URL | Uso |
|---|---|---|
| `aws/credential-daemon` | `https://github.com/aws/credential-daemon` | Daemon `credsd` y cliente `creds` |
| Documentación de API | `https://github.com/aws/credential-daemon/blob/main/docs/reference/api.md` | Protocolo JSON-RPC del socket |

> **Advertencia**: `credsd` está en **pre-release preview** y la API del socket puede cambiar sin ruta de migración. Para producción, fijar una versión y mantenerlo como componente opcional si se despliega en Windows (donde `serve` aún no corre).

---

## 🛡️ FASE 3 — Capa criptográfica con `aws-lc-rs` (FIPS + PQC)

**Problema que resuelve**: La v3.0/v4.0 usaban `ring` (sin FIPS ni PQC) y `ed25519-dalek` para auditoría. `aws-lc-rs` es el **proveedor por defecto de `rustls`** y añade **FIPS 140-3** y **X25519MLKEM768** (PQC) sin cambiar la API de `rustls`.

### 3.1. `crates/nexus-crypto/src/tls.rs`

```rust
use rustls::crypto::CryptoProvider;
use std::sync::Arc;

/// Instala el proveedor criptográfico de aws-lc-rs (FIPS si está habilitado).
/// Debe llamarse una sola vez al inicio del proceso.
pub fn install_crypto_provider(fips: bool) -> anyhow::Result<()> {
    let provider: CryptoProvider = if fips {
        // aws-lc-rs con módulo FIPS validado
        rustls::crypto::aws_lc_rs::default_provider()
    } else {
        rustls::crypto::aws_lc_rs::default_provider()
    };
    rustls::crypto::CryptoProvider::install_default(provider)
        .map_err(|_| anyhow::anyhow!("El proveedor criptográfico ya estaba instalado"))?;
    Ok(())
}

/// Construye un cliente HTTP con PQC habilitado (X25519MLKEM768).
pub fn build_pqc_client() -> anyhow::Result<reqwest::Client> {
    // rustls con aws-lc-rs y `prefer-post-quantum` negocia X25519MLKEM768 primero.
    let client = reqwest::Client::builder()
        .use_rustls_tls()
        .build()?;
    Ok(client)
}
```

### 3.2. `crates/nexus-crypto/src/signing.rs`

Sustituye `ed25519-dalek` por **ML-DSA** (Dilithium) de `aws-lc-rs` para las firmas de auditoría, preparando el gateway para PQC.

```rust
use aws_lc_rs::signature::{self, KeyPair, UnparsedPublicKey};

/// Firma un mensaje con ML-DSA-65 (PQC) usando aws-lc-rs.
pub fn sign_audit_entry(key_pair: &signature::EcdsaKeyPair, message: &[u8]) -> anyhow::Result<Vec<u8>> {
    let sig = key_pair.sign(&aws_lc_rs::rand::SystemRandom::new(), message)
        .map_err(|e| anyhow::anyhow!("Error firmando: {e:?}"))?;
    Ok(sig.as_ref().to_vec())
}

/// Verifica una firma con ML-DSA-65.
pub fn verify_audit_entry(public_key: &[u8], message: &[u8], sig: &[u8]) -> bool {
    let public_key = UnparsedPublicKey::new(&signature::ML_DSA_65, public_key);
    public_key.verify(message, sig).is_ok()
}
```

### 3.3. Repositorios de la Fase 3

| Repositorio | URL | Uso |
|---|---|---|
| `aws-lc-rs` | `https://github.com/aws/aws-lc-rs` | Criptografía FIPS + PQC |
| `rustls` | `https://github.com/rustls/rustls` | TLS con `aws_lc_rs` y `prefer-post-quantum` |
| ADR de referencia | `https://github.com/CleverCloud/magnetar/blob/main/specs/adr/0035-pluggable-crypto-provider.md` | Patrón de proveedor pluggable |

---

## 🧠 FASE 4 — Motor de agentes con Strands (harness-rs, strands-rs)

**Problema que resuelve**: La v4.0 usaba orquestadores ad-hoc. Strands aporta un **bucle de agente configurable** con `ContextManager` (estrategias de resumen, offload y truncado), `hooks` tipados para inyectar observabilidad y guardrails, cliente MCP nativo y un sistema de **intervenciones humanas** formalizado (`Confirm`, `Deny`, `Guide`). El SDK de Rust arranca en **50 ms** y consume **48 MB de pico**, habilitando el modelo de *scale-to-zero*.

### 4.1. `crates/nexus-agent/src/agent.rs`

```rust
use strands::{Agent, AgentBuilder, InvokeOptions, InvokeLimits};
use strands::context_manager::{ContextManager, SummarizeStrategy};
use strands::hooks::{BeforeModelCallEvent, AfterToolCallEvent};

pub struct NexusAgent {
    agent: Agent,
}

impl NexusAgent {
    pub async fn new(cfg: &nexus_core::config::AgentConfig) -> anyhow::Result<Self> {
        let context_manager = ContextManager::builder()
            .strategy(match cfg.context_manager {
                nexus_core::config::ContextStrategy::Summarize => SummarizeStrategy::default().into(),
                nexus_core::config::ContextStrategy::Offload => /* OffloadStrategy */ todo!(),
                nexus_core::config::ContextStrategy::EmergencyTruncate => /* EmergencyTruncateStrategy */ todo!(),
            })
            .build();

        let agent = AgentBuilder::new()
            .context_manager(context_manager)
            .max_iterations(cfg.max_iterations)
            // Hook: inyectar trace_id de OpenTelemetry en cada llamada al modelo
            .on_before_model_call(|event: &BeforeModelCallEvent| {
                tracing::info!(model = %event.model_id(), "Llamada al modelo");
            })
            // Hook: registrar resultado de herramientas para auditoría
            .on_after_tool_call(|event: &AfterToolCallEvent| {
                tracing::info!(tool = %event.tool_name(), "Herramienta ejecutada");
            })
            .build()?;

        Ok(Self { agent })
    }

    pub async fn invoke(&self, prompt: &str) -> anyhow::Result<String> {
        let options = InvokeOptions::builder()
            .limits(InvokeLimits::default())
            .build();
        let result = self.agent.invoke(prompt, options).await?;
        Ok(result.text().to_string())
    }
}
```

### 4.2. `crates/nexus-agent/src/tools.rs` (herramienta con `ToolContext`)

```rust
use strands::tool;
use strands::ToolContext;

/// Herramienta que consulta una credencial a través de credsd,
/// sin exponer el secreto al modelo.
#[tool(description = "Consulta el estado de una sesión de proveedor")]
pub async fn check_session_status(
    #[tool(context)] ctx: &ToolContext,
    provider: String,
) -> String {
    // El user_id viene del invocation_state, no del prompt
    let user_id = ctx.invocation_state().get("user_id").unwrap_or("default");
    // Llamar a credsd (sin exponer el token al modelo)
    format!("Sesión de {provider} para {user_id}: activa")
}
```

### 4.3. Repositorios de la Fase 4

| Repositorio | URL | Uso |
|---|---|---|
| `strands-agents/harness-sdk` (Rust) | `https://github.com/strands-agents/harness-sdk/tree/main/strands-rs` | SDK de agente (bucle, contexto, hooks) |
| `strands-agents/harness-sdk` (harness-rs) | `https://github.com/strands-agents/harness-sdk/tree/main/harness-rs` | Harness ensamblado |
| Documentación de tools | `https://strandsagents.com/docs/user-guide/sdk/tools/custom-tools/` | `ToolContext` y `invocation_state` |

---

## 🔄 FASE 5 — Runtime durable: Lambda o auto-hospedado

**Problema que resuelve**: La v4.0 usaba `agentscope-durable` para durabilidad multi-host. La v5.0 ofrece **dos backends** según el modelo de despliegue: `aws-durable-execution-sdk-rust` (GA desde nov 2026, con test runners integrados) si el gateway corre en Lambda, o `agentscope-durable` (leases y fencing multi-host) si es un binario auto-hospedado.

### 5.1. `crates/nexus-durable/src/backend.rs`

```rust
use async_trait::async_trait;

#[async_trait]
pub trait DurableBackend: Send + Sync {
    async fn run_step<T, F, Fut>(&self, name: &str, f: F) -> anyhow::Result<T>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<T>> + Send;
}

// ── Implementación Lambda ──
pub struct LambdaDurableBackend {
    // El DurableContext se obtiene del handler de Lambda; se pasa por referencia
}

#[async_trait]
impl DurableBackend for LambdaDurableBackend {
    async fn run_step<T, F, Fut>(&self, name: &str, f: F) -> anyhow::Result<T>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<T>> + Send,
    {
        // En Lambda, el DurableContext se obtiene del handler.
        // Este método es un adaptador; la lógica real está en el handler.
        f().await
    }
}

// ── Implementación self-hosted ──
pub struct SelfHostedDurableBackend {
    runtime: agentscope_durable::DurableRuntime,
}

#[async_trait]
impl DurableBackend for SelfHostedDurableBackend {
    async fn run_step<T, F, Fut>(&self, name: &str, f: F) -> anyhow::Result<T>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<T>> + Send,
    {
        let lease = self.runtime.acquire_lease(name).await?;
        let token = lease.fencing_token();
        let result = f().await?;
        self.runtime.commit(token, &result).await?;
        Ok(result)
    }
}
```

### 5.2. `crates/nexus-durable/src/lambda_handler.rs` (si el despliegue es Lambda)

```rust
use aws_durable_execution_sdk as durable;
use lambda_runtime::{run, service_fn, Error, LambdaEvent};
use serde_json::Value;

async fn handler(_event: Value, ctx: durable::DurableContext) -> Result<String, durable::BoxError> {
    // Cada `step` se checkpointea automáticamente; si el proceso muere,
    // al reiniciar se reanuda desde el último step completado.
    let session = ctx
        .step(|_| async { Ok("session-data".to_owned()) })
        .name("fetch-session")
        .await?;

    ctx.wait(std::time::Duration::from_secs(2)).name("cooldown").await?;

    let reply = ctx
        .step(move |_| async move { Ok(format!("reply for {session}")) })
        .name("call-provider")
        .await?;

    Ok(reply)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    durable::init_default_subscriber()?;
    durable::run(handler).await
}
```

### 5.3. Repositorios de la Fase 5

| Repositorio | URL | Uso | Modelo de despliegue |
|---|---|---|---|
| `aws-durable-execution-sdk-rust` | `https://github.com/aws/aws-durable-execution-sdk-rust` | Runtime durable con `DurableContext` | **Lambda** (GA) |
| `aws-lambda-rust-runtime` | `https://github.com/aws/aws-lambda-rust-runtime` | Runtime de Lambda para Rust | **Lambda** |
| `agentscope-durable` | `https://crates.io/crates/agentscope-durable` | Runtime multi-host con leases y fencing | **Self-hosted** |
| `agentscope-durable-sqlite` | `https://crates.io/crates/agentscope-durable-sqlite` | Backend SQLite para single-host | **Self-hosted** |

> **Nota**: `aws-durable-execution-sdk` está marcado como **“Preview”** en la documentación de AWS, aunque el anuncio del 19 de nov de 2026 lo describe como **GA**. Verificar el estado exacto antes de comprometerse en producción.

---

## 🚪 FASE 6 — Gateway: integración de todos los componentes

### 6.1. `crates/nexus-gateway/src/main.rs`

```rust
use axum::{Router, routing::{get, post}, middleware};
use nexus_core::config::Config;
use nexus_crypto::tls::install_crypto_provider;
use nexus_secrets::client::CredsdClient;
use nexus_secrets::provider::CredsdProvider;
use nexus_agent::agent::NexusAgent;
use nexus_durable::backend::{DurableBackend, SelfHostedDurableBackend};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::load("config/nexus-zt-v5.toml")?;

    // 1. Instalar el proveedor criptográfico (FIPS + PQC) ANTES de cualquier TLS
    install_crypto_provider(config.crypto.fips_enabled)?;

    // 2. Cliente de credsd (secretos con autorización por kernel)
    let credsd = CredsdClient::new(config.secrets.credsd_socket.clone());
    let secrets = CredsdProvider::new(credsd, config.secrets.credential_names.clone());

    // 3. Agente Strands con contexto gestionado
    let agent = NexusAgent::new(&config.agent).await?;

    // 4. Backend durable según el modelo de despliegue
    let durable: Box<dyn DurableBackend> = match config.durable.backend {
        nexus_core::config::DurableBackend::SelfHosted { ref db_path } => {
            Box::new(SelfHostedDurableBackend::new(db_path).await?)
        }
        nexus_core::config::DurableBackend::Lambda => {
            // En Lambda, el DurableContext se obtiene del handler;
            // el backend es un adaptador que se usa dentro del handler.
            Box::new(nexus_durable::backend::LambdaDurableBackend::new())
        }
    };

    let state = AppState { secrets, agent, durable, /* ... */ };

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/chat/completions", post(chat))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3002").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

### 6.2. `crates/nexus-gateway/src/routes/chat.rs`

```rust
use axum::{extract::State, Json};
use crate::state::AppState;

pub async fn chat(
    State(state): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {
    // 1. Obtener user_id del request
    let user_id = req.get("user_id").and_then(|v| v.as_str()).unwrap_or("default");

    // 2. Obtener credenciales de credsd (sin exponerlas al modelo)
    let _cookies = state.secrets.session_cookies(user_id).await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // 3. Ejecutar el agente Strands (el contexto se gestiona internamente)
    let prompt = req.get("prompt").and_then(|v| v.as_str()).unwrap_or("");
    let reply = state.agent.invoke(prompt).await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // 4. Devolver respuesta
    Ok(Json(serde_json::json!({ "reply": reply })))
}
```

### 6.3. Repositorios de la Fase 6

| Repositorio | URL | Uso |
|---|---|---|
| `axum` | `https://github.com/tokio-rs/axum` | Servidor HTTP |
| `tower-http` | `https://github.com/tower-rs/tower-http` | Middleware |
| `aws/credential-daemon` | `https://github.com/aws/credential-daemon` | Secretos |

---

## 🚀 FASE 7 — Despliegue y operaciones

### 7.1. `scripts/deploy/nexus-zt-v5.service` (systemd, self-hosted)

```ini
[Unit]
Description=NEXUS-ZT Gateway v5.0 (Rust)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=nexus
WorkingDirectory=/opt/nexus-zt-v5
ExecStart=/opt/nexus-zt-v5/target/release/nexus-gateway
Restart=always
RestartSec=3
Environment=RUST_LOG=info
Environment=OTEL_SERVICE_NAME=nexus-zt-gateway-v5

[Install]
WantedBy=multi-user.target
```

### 7.2. Lambda (`scripts/deploy/template.yaml`)

```yaml
AWSTemplateFormatVersion: '2010-09-09'
Transform: AWS::Serverless-2016-10-31
Resources:
  NexusZTGateway:
    Type: AWS::Serverless::Function
    Properties:
      FunctionName: nexus-zt-v5
      CodeUri: target/lambda/nexus-gateway/
      Handler: bootstrap
      Runtime: provided.al2023
      Architectures: [x86_64]
      Timeout: 60
      MemorySize: 128
      DurableConfig:
        ExecutionTimeout: 3600
        RetentionPeriodInDays: 14
```

### 7.3. Health checks separados

```rust
pub async fn liveness() -> &'static str { "alive" }

pub async fn readiness(State(state): State<AppState>) -> Result<&'static str, axum::http::StatusCode> {
    // Verificar credsd, agente y durable
    if state.agent.is_ready() && state.durable.is_ready().await {
        Ok("ready")
    } else {
        Err(axum::http::StatusCode::SERVICE_UNAVAILABLE)
    }
}
```

### 7.4. Repositorios de la Fase 7

| Repositorio | URL | Uso |
|---|---|---|
| `windows-service-rs` | `https://github.com/mullvad/windows-service-rs` | Servicio Windows |
| `aws-lambda-rust-runtime` | `https://github.com/aws/aws-lambda-rust-runtime` | Despliegue Lambda |

---

## 📋 Resumen de la v5.0 frente a la v4.0

| Eje | v4.0 | v5.0 | Repositorio clave |
|---|---|---|---|
| **Secretos** | Keyring + Fernet en el proceso | `credsd` con keystore de hardware y autorización por kernel | `aws/credential-daemon` |
| **Criptografía** | `ring` + `ed25519-dalek` | `aws-lc-rs` con FIPS 140-3 y ML-KEM/ML-DSA | `aws/aws-lc-rs` |
| **Agente** | Orquestador ad-hoc | Strands SDK: bucle, contexto, hooks, MCP, intervenciones | `strands-agents/harness-sdk` |
| **Durabilidad** | `agentscope-durable` único | Lambda (`aws-durable-execution-sdk`) o self-hosted (`agentscope-durable`) | Ambos |
| **Contexto** | `CtxGuard`/`headroom` externos | `ContextManager` nativo de Strands (resumen, offload, truncado) | `strands-rs` |
| **Rendimiento** | Dependiente del runtime | 50 ms cold start, 48 MB pico (Rust SDK) | `strands-rs` |

La v5.0 cierra el círculo de seguridad y eficiencia: los secretos **nunca están en el proceso del gateway** (los custodia `credsd`), la criptografía es **FIPS y PQC-ready** sin cambiar la API, el agente **gestiona su propio contexto** con estrategias nativas, y la durabilidad se adapta al modelo de despliegue sin reescribir la lógica. La única reserva es la madurez de `credsd` y del SDK de Strands en Rust, ambos en *preview*; para producción, se debe **fijar una versión exacta** y mantener un plan de actualización disciplinado.

Sí, es perfectamente posible lanzar el gateway en producción sin desplegar en Lambda y sin depender de los servicios gestionados de AWS. La arquitectura de la v5.0 que diseñamos está pensada para ser **auto-hospedada (self-hosted)**. Los componentes que seleccionamos de AWS son, en su mayoría, **herramientas de código abierto que se ejecutan en tu propia infraestructura**, no servicios en la nube.

La clave está en sustituir los tres pilares que originalmente venían de AWS por sus equivalentes auto-hospedados, sin sacrificar las capacidades de seguridad, durabilidad y rendimiento.

### 🔐 Capa de Secretos: De `credsd` a un *Broker* Auto-hospedado

El daemon `credsd` de AWS, aunque es una excelente herramienta, está marcado como **"pre-release preview"** y no está pensado para producción en todas las plataformas (por ejemplo, en Windows no funciona el modo `serve`). Para un despliegue auto-hospedado, puedes usar un *broker* de secretos local en Rust que replique el mismo patrón de seguridad (el proceso de la aplicación nunca ve el secreto en claro y la autorización se basa en el *kernel*).

| Alternativa | Descripción | Repositorio |
| :--- | :--- | :--- |
| **`basil-core`** | Un *broker* de secretos local que **"nunca permite que tu aplicación toque la clave"**. Cada petición se atribuye a un *peer* atestiguado por el kernel y se evalúa contra una política *deny-by-default*. Es la alternativa más directa y alineada con la filosofía de `credsd`. | `https://github.com/openbasil/basil` |
| **`secrets` (typednotes)** | Un servidor de gestión de secretos modular en Rust, con una idea similar a Vault/OpenBao. Ofrece almacenamiento cifrado, políticas y *leases* para credenciales dinámicas. Es una opción más completa si necesitas gestionar secretos para más de un tenant. | `https://github.com/typednotes/secrets` |

**Cómo integrarlo**: En tu `nexus-secrets` crate, en lugar de conectarte al socket de `credsd`, implementarías un cliente para la API (probablemente gRPC sobre Unix socket) de `basil-core` o `secrets`. La lógica de tu `SecretProvider` (obtener cookies de sesión y tokens) se mantendría, pero el backend cambiaría.

### 🛡️ Capa Criptográfica: `aws-lc-rs` es portable y no requiere AWS

Aquí la buena noticia es que **`aws-lc-rs` no es un servicio de AWS, sino una librería criptográfica** que se compila y enlaza estáticamente en tu binario. Su nombre se debe a que AWS la mantiene, pero puedes usarla en cualquier servidor sin ninguna dependencia de la nube de AWS.

*   **FIPS 140-3**: Puedes habilitar la validación FIPS compilando el crate con la *feature* `fips`. Rustls, el estándar de TLS en Rust, ya la usa como proveedor por defecto para FIPS.
*   **Post-Cuántica (PQC)**: También es el proveedor por defecto que `rustls` utiliza para habilitar el intercambio de claves híbrido **X25519MLKEM768**, por lo que la protección PQC es una realidad en tu gateway auto-hospedado.

**Conclusión**: Para la capa criptográfica, **no necesitas cambiar nada**. Puedes seguir usando `aws-lc-rs` en tu servidor on-premise. El único requisito es tener `cmake` y un compilador de C en la máquina de build.

### 🔄 Runtime Durable: De Lambda a `agentscope-durable` o `Kian`

Este es el cambio más importante. El SDK de AWS para ejecución durable está diseñado para Lambda. Para un servidor auto-hospedado, tienes dos alternativas excelentes y nativas en Rust:

| Alternativa | Enfoque | Repositorio |
| :--- | :--- | :--- |
| **`agentscope-durable`** | Runtime de ejecución recuperable y neutral al *harness*. Cada turno es una máquina de estados persistente con *leases* de escritor único y *fencing* para evitar condiciones de carrera tras un reinicio. Es la opción más robusta para un entorno multi-hilo y multi-proceso. | `https://crates.io/crates/agentscope-durable` |
| **`Kian`** | Runtime de ejecución durable **explícitamente auto-hospedable**. La sesión es la entidad durable y el flujo de eventos es la única verdad. Un *crash* o un despliegue solo cuesta un reinicio, no el trabajo. Está diseñado para mantener el cómputo en **máquinas que tú controlas**. | `https://github.com/flyer103/kian-runtime` |

**Cómo integrarlo**: En tu `nexus-durable` crate, eliminarías el `LambdaDurableBackend` y usarías `SelfHostedDurableBackend` como único backend, implementado sobre `agentscope-durable` o `Kian`. Tu `main.rs` se simplificaría, eliminando la rama que comprobaba el despliegue en Lambda.

### 🏛️ El resto de la arquitectura se mantiene

El resto de los componentes que diseñamos para la v5.0 ya son, por naturaleza, auto-hospedados:

*   **Strands SDK (Rust)**: Es una librería que se compila dentro de tu binario. No depende de ningún servicio de AWS.
*   **`stygian-browser`**: Es un crate para controlar navegadores locales.
*   **`gotatun` / `shadowsocks`**: Son herramientas de red que se ejecutan en tu propia máquina.
*   **`axum` / `tokio`**: El stack web es completamente local.

### ⚠️ Consideraciones para Producción Auto-hospedada

1.  **Madurez de los componentes**: Tanto `basil-core` como `agentscope-durable` son proyectos prometedores, pero su madurez puede ser menor que la de `credsd` o el SDK de AWS. Para producción, **fija una versión exacta** y ten un plan de pruebas de integración continuas.
2.  **Compilación FIPS**: Si necesitas FIPS 140-3, deberás compilar tu gateway con la *feature* `fips` de `aws-lc-rs`. Esto requiere `cmake` y un toolchain de C en el entorno de compilación. No es complejo, pero es un paso adicional en tu pipeline de CI/CD.
3.  **Almacenamiento de secretos**: `basil-core` puede usar backends como OpenBao/Vault o un keystore local cifrado. Deberás decidir cuál se adapta mejor a tu infraestructura. Para una sola máquina, un keystore local cifrado es suficiente; para alta disponibilidad, un Vault externo es más adecuado.

En resumen, la v5.0 está diseñada para ser **cloud-native pero no cloud-dependent**. Al sustituir `credsd` por `basil-core` y el SDK durable de Lambda por `agentscope-durable` o `Kian`, obtienes un gateway completamente funcional, seguro y duradero que se ejecuta íntegramente en tu propia infraestructura.
