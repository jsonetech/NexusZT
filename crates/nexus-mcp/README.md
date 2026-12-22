# nexus-mcp

Read-only MCP verifier server for NexusZT, built on the official Rust SDK
([`rmcp`](https://crates.io/crates/rmcp)). It exposes the public `nexus-acp`
verification API as MCP tools so any assistant can check a receipt, a Merkle
proof, or a crypto-agility checkpoint. No tool writes data, reads secrets, or
touches the network.

## Tools

| Tool | Arguments | Structured result |
|---|---|---|
| `verify_attestation` | `attestation` (SignedReceipt JSON object or string), optional `expectedPrevHash` | `valid`, `code`, `error`, `kid`, `payloadSha256` |
| `verify_inclusion` | `leaf`, `sequence`, `treeSize`, `proof`, `root` (hex SHA-256 hashes) | `valid` |
| `verify_consistency` | `oldSize`, `oldRoot`, `newSize`, `newRoot`, `proof` (hex SHA-256 hashes) | `valid` |
| `verify_checkpoint` | `checkpoint` (CheckpointV2 JSON), `policy` (VerifyPolicy JSON), `mode` (`observe` or `enforce`) | `decision`, `ruleId`, `shadow` (observe only) |

Every verdict comes from the same `nexus-acp` functions the CLI uses; the tool
only decodes arguments and shapes the result as structured JSON content.

## Run

```sh
# stdio (what MCP clients spawn)
cargo run -p nexus-mcp --bin nexus-mcp

# Streamable HTTP at http://127.0.0.1:8931/mcp
cargo run -p nexus-mcp --bin nexus-mcp -- --http
cargo run -p nexus-mcp --bin nexus-mcp -- --http --bind 0.0.0.0:8931
```

Register the stdio server in an MCP client configuration:

```json
{
  "mcpServers": {
    "nexus-verifier": {
      "command": "nexus-mcp"
    }
  }
}
```

Logs go to stderr (`RUST_LOG` controls them); stdout carries the stdio protocol.

## Test

```sh
cargo test -p nexus-mcp --locked
```

The suite includes differential tests against `nexus-acp` on the golden receipt
vectors, and rmcp client tests over both transports (stdio child process and
Streamable HTTP).
