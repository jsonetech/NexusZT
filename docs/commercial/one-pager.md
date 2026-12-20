# NEXUS-ZT - Verifiable decision attestations

**The problem.** Decisions about API calls (who approved, which policy was
applied, what the provider answered) live today in logs the operator signs
itself and can rewrite. An auditor or a customer has to *trust* the operator.

**The product.** A signed attestation of every decision, over the flows the
customer already runs: which policy was applied, who approved, what the
provider answered. Verifiable by a third party **without handing over the full
log** and without trusting the operator.

## How it works

1. Every decision emits a signed receipt (Ed25519), hash-chained.
2. Receipts form a Merkle tree (RFC 9162): an inclusion proof shows that *this*
   receipt is in the log without revealing the others.
3. The tree checkpoint is anchored to a third party (RFC 3161 TSA) and to an
   append-only witness: rewriting the log becomes a detectable fork.
4. An external verifier checks it with `openssl` + `sha256sum`, without the
   repository and without keys. Crypto agility: Ed25519 + ML-DSA-65 for the
   post-quantum migration.

## Why it is not disintermediated

It is not an API proxy or a gateway a customer can bypass by changing a base
URL: it is evidence *about* their flows. The attestation is worth something
because it is independently verifiable.

## The numbers

| Model | $10k MRR means | Bypassable? |
| --- | --- | --- |
| Charge per connection | 1,235,788 calls/month | Yes: change the base URL |
| **Attestation at $10** | **1,000/month** | No: evidence is not substitutable |

- **Not every event pays $10.** A $300k fine for 1.87M late reports is
  $0.16/report; at $10 per attestation that would be 62x the fine. The market
  is **high-value, low-volume** events: approval, consent, dispute.
- **Verified lead pool** of sites that already publish APIs: **293,002**.

## What exists today (not a mockup)

Merkle log RFC 9162 with inclusion and consistency proofs, a real TSA token
verified against DigiCert live, an evidence bundle a third party verifies
without the repository, truncation and rewrite detection, Ed25519 + ML-DSA-65
double signing, and contract coverage between the backend and the dashboard.

**Ask:** 30 minutes to understand your decision flow and show you an
attestation of one of your real events, verifiable on your own machine.
