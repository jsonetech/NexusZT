# ADR 0006: AI Through build.nvidia.com via nexus-providers and nexus-context

- Status: Accepted
- Date: 2026-12-16

## Context
Atelier uses AI for generation and assistance. The workspace already owns
`nexus-providers` (model provider abstraction) and `nexus-context` (context
assembly and token accounting). A direct provider client inside Atelier would
duplicate credentials, retries, rate limiting, and context handling.

## Decision
1. All model calls go through **`nexus-providers`**, configured against
   **build.nvidia.com** endpoints (NVIDIA-hosted models).
2. Context assembly, truncation, and token budgeting go through
   **`nexus-context`**.
3. Atelier crates never instantiate a direct HTTP client to a model provider;
   `atelier-adapters` implements the AI gateway port by calling those workspace
   crates.
4. API keys are supplied by the existing secret/provider configuration, never
   hardcoded or stored in the repository.

## Consequences
- One place to change models, endpoints, credentials, retries, and tracing.
- Atelier inherits the provider stack's behavior and version constraints.
- Tests use a fake gateway port; no network access in unit tests.
- Token accounting and context limits stay consistent across products.

## Alternatives
- **Direct `reqwest` calls to build.nvidia.com**: rejected because it duplicates
  the provider abstraction and bypasses shared context handling.
- **A separate OpenAI-compatible client**: rejected for the same duplication.
- **Local models only**: rejected because the product decision is to use
  build.nvidia.com-hosted models.
