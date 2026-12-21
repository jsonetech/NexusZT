// swift-tools-version: 6.0
import PackageDescription

// The MCP Swift SDK supports Apple platforms and Linux, not Windows, so this
// package is kept separate from the NexusAcp FFI wrapper (which builds on
// Windows). Build it in WSL/Linux or on macOS.
let package = Package(
    name: "NexusMcpClient",
    products: [
        .library(name: "NexusMcpClient", targets: ["NexusMcpClient"]),
        .executable(name: "nexus-mcp-tools", targets: ["NexusMcpTools"]),
    ],
    dependencies: [
        .package(url: "https://github.com/modelcontextprotocol/swift-sdk.git", from: "1.0.0"),
    ],
    targets: [
        .target(
            name: "NexusMcpClient",
            dependencies: [.product(name: "MCP", package: "swift-sdk")]
        ),
        .executableTarget(name: "NexusMcpTools", dependencies: ["NexusMcpClient"]),
    ]
)
