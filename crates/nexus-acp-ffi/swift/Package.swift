// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "NexusAcp",
    products: [
        .library(name: "NexusAcp", targets: ["NexusAcp"]),
    ],
    targets: [
        // The canonical header lives once in crates/nexus-acp-ffi/include and is
        // referenced from the module map so this copy can never drift.
        .systemLibrary(name: "CNexusAcp", path: "Sources/CNexusAcp"),
        .target(name: "NexusAcp", dependencies: ["CNexusAcp"]),
        .testTarget(name: "NexusAcpTests", dependencies: ["NexusAcp"]),
    ]
)
