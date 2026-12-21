import Foundation
import NexusMcpClient

let endpointString = CommandLine.arguments.dropFirst().first ?? "http://127.0.0.1:3002/v1/mcp"
guard let endpoint = URL(string: endpointString) else {
    FileHandle.standardError.write(Data("Invalid endpoint URL: \(endpointString)\n".utf8))
    exit(1)
}

let client = NexusMcpClient()
try await client.connect(endpoint: endpoint)
print("Connected to \(endpoint.absoluteString)")

let tools = try await client.tools()
print("Tools:", tools.map(\.name).joined(separator: ", "))

for text in try await client.overview() {
    print("Overview:", text)
}
