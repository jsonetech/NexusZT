//! CHECKLIST WIRE-1..3 (leer el fuente real antes de escribir una línea):
//!  WIRE-1  Firma exacta de la llamada de sellado de nexus-acp (¿sync rusqlite?
//!          ¿async PG HA?). Si async: construir el inner dentro de un hilo con
//!          current-thread runtime y envolver con bridge::spawn_sync.
//!  WIRE-2  ¿Expone ACP un receipt_id propio (rutas /v1/acp/receipt,
//!          /admin/acp/receipts)? Si sí, propagarlo; si no, dejar None.
//!  WIRE-3  CRÍTICO: el JSON del executor es el PAYLOAD. Mapearlo al campo de
//!          evento del receipt real; los canonical v1.2 bytes y el leaf hash
//!          los produce ACP. Jamás recomputar el leaf aquí.
//!  Extra: mapear el error real de "línea completa corrupta" [V·README] a
//!          AcpError::Corrupt (no a Other): de ello depende el latch.
use crate::acp::{AcpAppend, AcpError, AcpHead, AcpLog};

#[derive(Debug)]
pub struct RealAcp { /* handles reales: pool SQLite/PG, tenant, log_id… */ }

impl AcpLog for RealAcp {
    fn append(&mut self, _payload_canonical: &[u8]) -> Result<AcpAppend, AcpError> {
        unimplemented!("WIRE-1/2/3: mapear a la API real de nexus-acp")
    }
    fn head(&self) -> AcpHead {
        unimplemented!("WIRE-1: tree_size/root del log real")
    }
}

/// Constructor usado por los tests reales. Lee configuración del entorno
/// (NEXUS_ACP_DSN / NEXUS_ZT_TOKEN / tenant) como hace el gateway. [D]
pub fn sealer_from_env() -> nx_effects::ports::ReceiptSealerBox {
    unimplemented!("WIRE-1: construir RealAcp (+spawn_sync si async) y AcpSealer::new")
}