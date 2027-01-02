//! Si la API real de ACP es async (gateway axum/tokio), el pegamento construye un
//! AcpLog sync dentro de un hilo dedicado con su propio current-thread runtime.
//! Este helper es std puro: el adaptador y A0 siguen siendo síncronos. [D]
use crate::acp::{AcpAppend, AcpError, AcpHead, AcpLog};
use std::sync::mpsc::{self, Sender};

#[derive(Debug)]
enum Cmd {
    Append(Vec<u8>, Sender<Result<AcpAppend, AcpError>>),
    Head(Sender<AcpHead>),
}

#[derive(Debug)]
pub struct SyncAcp { tx: Sender<Cmd> }

impl AcpLog for SyncAcp {
    fn append(&mut self, payload: &[u8]) -> Result<AcpAppend, AcpError> {
        let (rtx, rrx) = mpsc::channel();
        self.tx.send(Cmd::Append(payload.to_vec(), rtx))
            .map_err(|_| AcpError::Other("worker de sellado caído".into()))?;
        rrx.recv().map_err(|_| AcpError::Other("worker sin respuesta".into()))?
    }
    fn head(&self) -> AcpHead {
        let (rtx, rrx) = mpsc::channel();
        self.tx.send(Cmd::Head(rtx)).expect("worker vivo");
        rrx.recv().expect("worker responde head")
    }
}

/// Lanza el hilo propietario del AcpLog real. El pegamento async vive DENTRO de
/// `inner` (construido por el gateway); este crate no conoce tokio.
pub fn spawn_sync(mut inner: Box<dyn AcpLog>) -> SyncAcp {
    let (tx, rx) = mpsc::channel::<Cmd>();
    std::thread::Builder::new().name("nx-acp-seal".into()).spawn(move || {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Append(b, reply) => { let _ = reply.send(inner.append(&b)); }
                Cmd::Head(reply) => { let _ = reply.send(inner.head()); }
            }
        }
    }).expect("hilo de sellado");
    SyncAcp { tx }
}