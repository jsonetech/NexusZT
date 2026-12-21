import CNexusAcp
import Foundation

/// The stable error codes of the C ABI (mirror of `codes.rs`).
///
/// This table is a contract: codes are never renumbered or reused once
/// shipped. An unknown code is kept raw in ``NexusAcpError/code`` and maps to
/// `nil` in ``NexusAcpError/known``.
public enum NexusAcpCode: Int32, CaseIterable, Sendable {
    case ok = 0
    case verification = -1
    case chain = -2
    case proof = -3
    case unknownAlgorithm = -4
    case policy = -5
    case malformed = -6
    case nullPointer = -7
    case internalFailure = -8
}

/// A non-zero return from the C ABI.
public struct NexusAcpError: Error, Equatable, Sendable {
    /// The raw code, kept even when this version does not know it.
    public let code: Int32

    /// The code as a known case, or `nil` for a code from a newer library.
    public var known: NexusAcpCode? {
        NexusAcpCode(rawValue: code)
    }
}

/// Swift wrapper over the `nexus-acp-ffi` C ABI.
///
/// It adds no policy of its own: the Rust side decides, this only marshals.
/// Every function fails closed (a non-zero code throws, never returns).
public enum NexusAcp {
    /// How a checkpoint is verified.
    public enum Mode: UInt32, Sendable {
        /// Apply the decision.
        case enforce = 0
        /// Accept, but report what Enforce would have decided.
        case observe = 1
    }

    private static func throwIfFailed(_ code: Int32) throws {
        if code != NexusAcpCode.ok.rawValue {
            throw NexusAcpError(code: code)
        }
    }

    /// Verify that `record` is leaf `index` of a tree of `treeSize` leaves
    /// whose root is `root`, given `proof` (32-byte sibling hashes, bottom-up).
    public static func verifyInclusion(
        record: Data,
        index: UInt64,
        treeSize: UInt64,
        proof: Data,
        root: Data
    ) throws {
        guard root.count == 32 else {
            throw NexusAcpError(code: NexusAcpCode.malformed.rawValue)
        }
        let code = record.withUnsafeBytes { recordBytes in
            proof.withUnsafeBytes { proofBytes in
                root.withUnsafeBytes { rootBytes in
                    nexus_acp_verify_inclusion(
                        recordBytes.bindMemory(to: UInt8.self).baseAddress, record.count,
                        index, treeSize,
                        proofBytes.bindMemory(to: UInt8.self).baseAddress, proof.count,
                        rootBytes.bindMemory(to: UInt8.self).baseAddress
                    )
                }
            }
        }
        try throwIfFailed(code)
    }

    /// Verify that the tree of `newSize` leaves with `newRoot` extends the
    /// tree of `oldSize` leaves with `oldRoot`, given a `proof`.
    public static func verifyConsistency(
        oldSize: UInt64,
        newSize: UInt64,
        proof: Data,
        oldRoot: Data,
        newRoot: Data
    ) throws {
        guard oldRoot.count == 32, newRoot.count == 32 else {
            throw NexusAcpError(code: NexusAcpCode.malformed.rawValue)
        }
        let code = proof.withUnsafeBytes { proofBytes in
            oldRoot.withUnsafeBytes { oldBytes in
                newRoot.withUnsafeBytes { newBytes in
                    nexus_acp_verify_consistency(
                        oldSize, newSize,
                        proofBytes.bindMemory(to: UInt8.self).baseAddress, proof.count,
                        oldBytes.bindMemory(to: UInt8.self).baseAddress,
                        newBytes.bindMemory(to: UInt8.self).baseAddress
                    )
                }
            }
        }
        try throwIfFailed(code)
    }

    /// Verify one signed receipt (JSON) against the public key it embeds,
    /// optionally against the expected previous hash.
    public static func verifyReceipt(
        _ json: Data,
        expectedPrevHash: String? = nil
    ) throws {
        let code = json.withUnsafeBytes { jsonBytes in
            if let expectedPrevHash {
                let prev = Array(expectedPrevHash.utf8)
                return prev.withUnsafeBufferPointer { prevBytes in
                    nexus_acp_verify_receipt(
                        jsonBytes.bindMemory(to: UInt8.self).baseAddress, json.count,
                        prevBytes.baseAddress, prev.count
                    )
                }
            }
            return nexus_acp_verify_receipt(
                jsonBytes.bindMemory(to: UInt8.self).baseAddress, json.count, nil, 0
            )
        }
        try throwIfFailed(code)
    }

    /// Verify a `CheckpointV2` (JSON) against a `VerifyPolicy` (JSON).
    ///
    /// Returns the code Enforce would have returned; in ``Mode/observe`` the
    /// call itself throws only on early errors, so the returned code is the
    /// measurement a canary needs.
    @discardableResult
    public static func verifyCheckpoint(
        _ checkpointJSON: Data,
        policy policyJSON: Data,
        mode: Mode
    ) throws -> Int32 {
        var shadow: Int32 = Int32.min
        let code = checkpointJSON.withUnsafeBytes { checkpointBytes in
            policyJSON.withUnsafeBytes { policyBytes in
                nexus_acp_verify_checkpoint(
                    checkpointBytes.bindMemory(to: UInt8.self).baseAddress, checkpointJSON.count,
                    policyBytes.bindMemory(to: UInt8.self).baseAddress, policyJSON.count,
                    mode.rawValue, &shadow
                )
            }
        }
        try throwIfFailed(code)
        return shadow
    }
}
