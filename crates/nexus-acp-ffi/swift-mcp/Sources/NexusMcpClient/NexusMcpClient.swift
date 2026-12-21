import Foundation
import MCP

/// A small client for the NexusZT gateway's MCP endpoint (`POST /v1/mcp`).
///
/// The endpoint requires the gateway bearer token; `HTTPClientTransport`
/// documents its own authorization options, and this wrapper deliberately does
/// not guess them - configure the token on the transport when you construct it.
public struct NexusMcpClient {
    private let client: Client

    public init(name: String = "nexus-zt-app", version: String = "0.1.0") {
        self.client = Client(name: name, version: version)
    }

    /// Connect to the gateway MCP endpoint (for example `http://127.0.0.1:3002/v1/mcp`).
    public func connect(endpoint: URL) async throws {
        let transport = HTTPClientTransport(endpoint: endpoint)
        _ = try await client.connect(transport: transport)
    }

    /// The tools the gateway exposes (`nexus_gateway_overview`,
    /// `nexus_arbitrate_toon`, `nexus_list_acp_agents`, ...).
    public func tools() async throws -> [Tool] {
        try await client.listTools().tools
    }

    /// Call `nexus_gateway_overview` (it takes no arguments) and return its text.
    public func overview() async throws -> [String] {
        let result = try await client.callTool(name: "nexus_gateway_overview", arguments: [:])
        return result.content.compactMap(\.textValue)
    }
}
