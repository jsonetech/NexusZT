# ADR 0005: Payment Boundary - Hosted Card Capture, Idempotent Webhooks, Double-Entry Ledger

- Status: Accepted
- Date: 2026-12-16

## Context
Atelier sells licenses and digital goods. Card data must never enter the
application, and money movement must stay reconcilable and auditable. The product
integrates a payment service provider (PSP); it does not become one and does not
hold funds.

## Decision
1. **Hosted card capture only**: card fields are collected through PSP-hosted
   fields or a PSP-hosted redirect. No PAN, CVV, or expiry ever reaches our UI,
   logs, database, or support tooling.
2. **Idempotent webhooks**: webhook payloads are signature-verified and processed
   idempotently by provider event ID, so retries and duplicates cannot double-count
   a payment.
3. **Double-entry ledger**: every payment, refund, fee, and payout is recorded as
   balanced debit/credit entries. Balances are derived, never overwritten.
4. **Consent before delivery**: terms and consent are recorded before a license is
   issued or digital goods are delivered; entitlement comes from ledger and
   webhook state, never from the browser success page.
5. Reconciliation between PSP reports and the ledger is a scheduled, reported job.

## Consequences
- Card-data scope stays with the PSP; our systems store only provider references.
- Webhook endpoints need signature verification, replay protection, and a durable
  event log.
- The ledger becomes the source of truth for entitlements, refunds, and disputes.
- Reconciliation and ledger invariants require tests and monitoring.

## Alternatives
- **Direct card APIs with our own form**: rejected because card data would enter
  the application.
- **Granting access from the client-side success redirect**: rejected because it is
  spoofable and races the webhook.
- **Single-entry payment records**: rejected because refunds, fees, and payouts
  would not reconcile.
