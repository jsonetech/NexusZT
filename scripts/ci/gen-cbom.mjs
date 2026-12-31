#!/usr/bin/env node
// Build a CycloneDX 1.5 cryptography inventory (CBOM) from Cargo.lock.
//
// Usage: node scripts/ci/gen-cbom.mjs [--lock <path>]
//
// The CBOM is the inventory half of F6: it records which cryptographic
// components (and versions) this repository actually ships, so a future
// algorithm migration can diff the inventory instead of trusting prose.
import { readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { dirname, join, resolve } from "node:path";

// Curated map: crate name -> the cryptographic asset it provides.
// Extend it when a new crypto dependency is added; an unlisted crate is not
// silently assumed to be non-cryptographic forever - it just is not inventoried.
export const CRYPTO = new Map([
  ["aws-lc-rs", "General-purpose cryptography provider (aws-lc, FIPS-capable)"],
  ["ed25519-dalek", "Ed25519 signatures"],
  ["sha2", "SHA-2 hash functions"],
  ["rustls", "TLS protocol implementation"],
  ["rustls-webpki", "X.509 path validation for TLS"],
  ["chacha20poly1305", "ChaCha20-Poly1305 AEAD"],
  ["gotatun", "WireGuard protocol"],
  ["shadowsocks-rust", "Shadowsocks AEAD protocol"],
  ["zeroize", "Secret erasure (support)"],
  // D0: pure-Rust RFC 3161 CMS/X.509 verification in nexus-verify (WASM-compatible).
  ["rsa", "RSA public-key signatures (PKCS#1 v1.5 and PSS)"],
  ["p256", "ECDSA P-256 signatures"],
  ["p384", "ECDSA P-384 signatures"],
  ["ecdsa", "ECDSA signature primitives"],
  ["elliptic-curve", "Elliptic-curve arithmetic and encoding"],
  ["signature", "Signature verification traits"],
  ["crypto-bigint", "Big-integer arithmetic for public-key crypto"],
  ["cms", "CMS SignedData parsing (RFC 5652)"],
  ["der", "DER ASN.1 encoding and decoding"],
  ["spki", "SubjectPublicKeyInfo and AlgorithmIdentifier types"],
  ["x509-cert", "X.509 certificate and extension parsing"],
  ["pkcs1", "PKCS#1 RSA key encoding"],
  ["pkcs8", "PKCS#8 / SubjectPublicKeyInfo key decoding"],
  ["sec1", "SEC1 elliptic-curve key encoding"],
  ["pem-rfc7468", "PEM encoding support"],
  // T4-raft: consensus log replication and protobuf serialization added in Phase 1.
  ["raft", "Consensus log replication (Raft protocol)"],
  ["raft-proto", "Raft protocol buffer definitions"],
  ["protobuf", "Protocol buffers serialization"],
  ["basil-proto", "Basil protocol buffer definitions"],
]);

export function repoRoot() {
  return resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
}

// Parse only the [[package]] blocks that carry a name and a version.
export function parseLock(text) {
  const packages = [];
  let current = null;
  for (const line of text.split(/\r?\n/)) {
    const block = line.match(/^\[\[package\]\]$/);
    if (block) {
      if (current) packages.push(current);
      current = {};
      continue;
    }
    if (!current) continue;
    const field = line.match(/^(\w+)\s*=\s*"([^"]*)"$/);
    if (field) {
      current[field[1]] = field[2];
      continue;
    }
    if (line.trim() === "") {
      packages.push(current);
      current = null;
    }
  }
  if (current) packages.push(current);
  return packages;
}

export function buildCbom(lockText) {
  const components = [];
  for (const pkg of parseLock(lockText)) {
    const asset = CRYPTO.get(pkg.name);
    if (!asset) continue;
    components.push({
      type: "cryptographic-asset",
      name: pkg.name,
      version: pkg.version,
      "bom-ref": `pkg:cargo/${pkg.name}@${pkg.version}`,
      description: asset,
      cryptoProperties: {
        assetType: "algorithm",
        algorithmProperties: { primitive: "other", executionEnvironment: "software-plain-ram" },
      },
    });
  }
  components.sort((a, b) => a["bom-ref"].localeCompare(b["bom-ref"]));
  return {
    bomFormat: "CycloneDX",
    specVersion: "1.5",
    version: 1,
    metadata: {
      component: { type: "application", name: "nexus-zt" },
      tools: [{ name: "gen-cbom.mjs", externalReferences: [{ type: "other", url: "scripts/ci/gen-cbom.mjs" }] }],
    },
    components,
  };
}

export function currentCbom() {
  const lock = readFileSync(join(repoRoot(), "Cargo.lock"), "utf8");
  return buildCbom(lock);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2);
  const lockIndex = args.indexOf("--lock");
  const text =
    lockIndex >= 0
      ? readFileSync(args[lockIndex + 1], "utf8")
      : readFileSync(join(repoRoot(), "Cargo.lock"), "utf8");
  process.stdout.write(`${JSON.stringify(buildCbom(text), null, 2)}\n`);
}
