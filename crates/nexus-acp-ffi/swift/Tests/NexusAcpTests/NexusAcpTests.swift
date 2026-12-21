import XCTest
@testable import NexusAcp

final class NexusAcpTests: XCTestCase {
    /// The code table is the shipped contract: this pins it so a renumbering
    /// fails the build, exactly like the Rust-side test.
    func testCodeTableIsPinned() {
        XCTAssertEqual(
            NexusAcpCode.allCases.map(\.rawValue),
            [0, -1, -2, -3, -4, -5, -6, -7, -8]
        )
    }

    func testUnknownCodesStayRaw() {
        let future = NexusAcpError(code: -42)
        XCTAssertNil(future.known)
        XCTAssertEqual(future.code, -42)
        XCTAssertEqual(NexusAcpError(code: -3).known, .proof)
    }

    /// Argument validation happens before any C call, so this runs even
    /// without the Rust library linked.
    func testAShortRootIsRefusedBeforeCallingIn() {
        XCTAssertThrowsError(
            try NexusAcp.verifyInclusion(
                record: Data(), index: 0, treeSize: 1, proof: Data(), root: Data([0])
            )
        ) { error in
            XCTAssertEqual(error as? NexusAcpError, NexusAcpError(code: -6))
        }
        XCTAssertThrowsError(
            try NexusAcp.verifyConsistency(
                oldSize: 0, newSize: 1, proof: Data(), oldRoot: Data(), newRoot: Data([0])
            )
        )
    }

    // The following tests call into the C ABI, so they need the Rust library
    // linked (built on the Mac as an XCFramework, or as a staticlib here):
    //   swift build ... && swift test
    // They are marked clearly instead of silently skipped.
    //
    // func testInclusionProofRoundTrips() throws { ... }
    // func testObserveReportsTheEnforcedCode() throws { ... }
}
