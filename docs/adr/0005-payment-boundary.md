# ADR 0005: Payment Boundary - Merchant of Record, Idempotent Webhooks, Double-Entry Ledger

- Status: Accepted
- Date: 2026-12-16
- Revised: 2026-12-17 - user corrected the earlier "own PSP" decision to a Merchant of Record (MoR).

## Context
Atelier sells licenses and digital goods. Card data must never enter the
application, and money movement must stay reconcilable and auditable. The product
uses a **Merchant of Record (MoR)** for the sale: the MoR is the merchant of record
for the transaction, collects and remits sales tax/VAT, processes payment, and
handles refunds and chargebacks. Atelier does not become a payment processor and
does not hold funds.

## Decision
1. **MoR-hosted checkout only**: payment details are collected on the MoR's hosted
   checkout. No PAN, CVV, or expiry ever reaches our UI, logs, database, or support
   tooling.
2. **MoR is the seller of record**: the MoR handles tax determination and
   remittance, invoicing, refunds, chargebacks and payment-method compliance. Our
   catalog remains the single price source; MoR product/price IDs are generated
   from it, never typed independently.
3. **Idempotent webhooks**: MoR webhook payloads are signature-verified and
   processed idempotently by event ID, so retries and duplicates cannot
   double-count a payment.
4. **Double-entry ledger**: every sale, refund, MoR fee, and settlement is recorded
   as balanced debit/credit entries. Balances are derived, never overwritten.
5. **Consent before delivery**: terms and consent are recorded before a license is
   issued or digital goods are delivered; entitlement comes from ledger and
   webhook state, never from the browser success page.
6. Reconciliation between MoR settlement reports and the ledger is a scheduled,
   reported job.

## Consequences
- Tax, payment-method, and chargeback compliance move to the MoR; our systems
  store only MoR references.
- MoR fees are higher than a raw PSP, and the customer relationship is mediated by
  the MoR's terms.
- Webhook endpoints need signature verification, replay protection, and a durable
  event log.
- The ledger becomes the source of truth for entitlements, refunds, and disputes.
- Reconciliation and ledger invariants require tests and monitoring.

## Alternatives
- **Own PSP integration (previous decision, revised)**: rejected after review
  because it shifts tax determination/remittance and payment compliance onto us.
- **Direct card APIs with our own form**: rejected because card data would enter
  the application.
- **Granting access from the client-side success redirect**: rejected because it is
  spoofable and races the webhook.
- **Single-entry payment records**: rejected because refunds, fees, and
  settlements would not reconcile.
