// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/typert.md`, MIT).
//!
//! Typed remote invocation registry, lookup wire declarations retained across
//! resolver unload, access-resource tags, and the exact 21-variant
//! `TypertGatewayErrorCode` taxonomy.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Exact 21-variant upstream Gateway error code taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypertGatewayErrorCode {
    #[serde(rename = "gateway/ambiguous-endpoint")]
    AmbiguousEndpoint,
    #[serde(rename = "gateway/arguments-invalid")]
    ArgumentsInvalid,
    #[serde(rename = "gateway/binding-invalid")]
    BindingInvalid,
    #[serde(rename = "gateway/context-failed")]
    ContextFailed,
    #[serde(rename = "gateway/context-not-found")]
    ContextNotFound,
    #[serde(rename = "gateway/context-unavailable")]
    ContextUnavailable,
    #[serde(rename = "gateway/definition-unavailable")]
    DefinitionUnavailable,
    #[serde(rename = "gateway/input-invalid")]
    InputInvalid,
    #[serde(rename = "gateway/interactions-forbidden")]
    InteractionsForbidden,
    #[serde(rename = "gateway/invocation-unavailable")]
    InvocationUnavailable,
    #[serde(rename = "gateway/lookup-failed")]
    LookupFailed,
    #[serde(rename = "gateway/lookup-not-found")]
    LookupNotFound,
    #[serde(rename = "gateway/lookup-unavailable")]
    LookupUnavailable,
    #[serde(rename = "gateway/method-unavailable")]
    MethodUnavailable,
    #[serde(rename = "gateway/peer-disposed")]
    PeerDisposed,
    #[serde(rename = "gateway/protocol")]
    Protocol,
    #[serde(rename = "gateway/provider-mismatch")]
    ProviderMismatch,
    #[serde(rename = "gateway/result-invalid")]
    ResultInvalid,
    #[serde(rename = "gateway/service-unavailable")]
    ServiceUnavailable,
    #[serde(rename = "gateway/signature-invalid")]
    SignatureInvalid,
    #[serde(rename = "gateway/uplink-overflow")]
    UplinkOverflow,
}

/// Stable wire declaration for a lookup retained even after its resolver unloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypertLookupDefinition {
    pub key: String,
    pub parameter: String,
    pub wire: String,
    pub host_type_symbol: String,
    pub wire_type_symbol: String,
}

/// Resource touched by a remote invocation (`global` or `(kind, id)`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RemoteAccessResource {
    Global,
    Scoped { resource_kind: String, id: String },
}

/// Invocation descriptor registered in [`TypertRegistry`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvocationDescriptor {
    pub id: String,
    pub namespace: String,
    pub method: String,
    pub stream: bool,
    #[serde(default)]
    pub parameters: Vec<String>,
}

/// Errors produced by [`TypertRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct TypertError {
    pub code: TypertGatewayErrorCode,
    pub message: String,
}

impl TypertError {
    fn new(code: TypertGatewayErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Registry of exported remote endpoints and retained lookup declarations.
#[derive(Debug, Default)]
pub struct TypertRegistry {
    endpoints: BTreeMap<String, InvocationDescriptor>,
    lookups: BTreeMap<String, (TypertLookupDefinition, bool)>,
}

impl TypertRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn endpoint_key(namespace: &str, method: &str) -> String {
        format!("{namespace}/{method}")
    }

    /// Registers an invocation descriptor, rejecting ambiguous duplicate endpoints.
    pub fn register_endpoint(&mut self, desc: InvocationDescriptor) -> Result<(), TypertError> {
        let key = Self::endpoint_key(&desc.namespace, &desc.method);
        if self.endpoints.contains_key(&key) {
            return Err(TypertError::new(
                TypertGatewayErrorCode::AmbiguousEndpoint,
                format!("endpoint '{key}' already registered"),
            ));
        }
        self.endpoints.insert(key, desc);
        Ok(())
    }

    pub fn resolve_endpoint(
        &self,
        namespace: &str,
        method: &str,
    ) -> Result<&InvocationDescriptor, TypertError> {
        let key = Self::endpoint_key(namespace, method);
        self.endpoints.get(&key).ok_or_else(|| {
            TypertError::new(
                TypertGatewayErrorCode::MethodUnavailable,
                format!("endpoint '{key}' is not registered"),
            )
        })
    }

    /// Registers a lookup wire declaration and marks its resolver active.
    pub fn register_lookup(&mut self, def: TypertLookupDefinition) {
        self.lookups.insert(def.key.clone(), (def, true));
    }

    /// Unloads the resolver while retaining the wire declaration (fails unavailable on lookup).
    pub fn unload_lookup_resolver(&mut self, key: &str) -> bool {
        if let Some((_, active)) = self.lookups.get_mut(key) {
            *active = false;
            true
        } else {
            false
        }
    }

    pub fn lookup_definition(&self, key: &str) -> Result<&TypertLookupDefinition, TypertError> {
        let Some((def, active)) = self.lookups.get(key) else {
            return Err(TypertError::new(
                TypertGatewayErrorCode::LookupNotFound,
                format!("lookup '{key}' is not declared"),
            ));
        };
        if !*active {
            return Err(TypertError::new(
                TypertGatewayErrorCode::LookupUnavailable,
                format!("lookup '{key}' declaration exists but resolver is unloaded"),
            ));
        }
        Ok(def)
    }

    #[must_use]
    pub fn list_endpoints(&self) -> Vec<InvocationDescriptor> {
        self.endpoints.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_lookup_declaration_after_unload_and_rejects_duplicate_endpoint() {
        let mut reg = TypertRegistry::new();
        let ep = InvocationDescriptor {
            id: "ep-1".into(),
            namespace: "session".into(),
            method: "read".into(),
            stream: false,
            parameters: vec!["sessionId".into()],
        };
        reg.register_endpoint(ep.clone()).unwrap();
        assert_eq!(
            reg.register_endpoint(ep).unwrap_err().code,
            TypertGatewayErrorCode::AmbiguousEndpoint
        );
        assert!(reg.resolve_endpoint("session", "read").is_ok());

        reg.register_lookup(TypertLookupDefinition {
            key: "session".into(),
            parameter: "session".into(),
            wire: "sessionId".into(),
            host_type_symbol: "Session".into(),
            wire_type_symbol: "SessionId".into(),
        });
        assert!(reg.lookup_definition("session").is_ok());
        assert!(reg.unload_lookup_resolver("session"));
        assert_eq!(
            reg.lookup_definition("session").unwrap_err().code,
            TypertGatewayErrorCode::LookupUnavailable
        );
    }
}
