# PAY-001 to PAY-008 Bank Transfer Deposits Specification

Status: Draft

## Purpose
Define inbound bank transfer deposit flows for ACH, wires, SEPA, Faster Payments, SWIFT, and local rails.

## Goals
- Reliable crediting with clear states and audit trails.
- Accurate reconciliation between bank statements and ledger.
- Consistent controls for holds, reversals, and returns.

## Non-Goals
- Bank partner selection or contract terms.
- UI screens for deposit initiation.

## Common Flow
1. Deposit intent created with unique reference and virtual account (when supported).
2. Bank transfer arrives at partner account.
3. Ingestion matches reference or virtual account to user.
4. Deposit posted to ledger with status: pending, posted, reversed, or failed.
5. Holds applied based on rail, tier, and risk signals.

## Rail-Specific Notes
- ACH standard (PAY-001): settlement 3-5 days, NACHA returns supported.
- ACH same-day (PAY-002): same-day windows, higher fees and limits.
- Domestic wire (PAY-003): near real-time posting, limited reversibility.
- International wire (PAY-004): FX and intermediary fees handled in reconciliation.
- SEPA (PAY-005): SEPA Credit Transfer with end-to-end reference.
- Faster Payments (PAY-006): near real-time, handle duplicate inbound messages.
- SWIFT (PAY-007): SWIFT MT or ISO 20022 messages with fee deductions.
- Local transfers (PAY-008): adapter per region with standardized mapping.

## Data and Ledger
- Deposit record: rail, amount, currency, reference, status, received_at, posted_at.
- Ledger posting uses atomic credit and fee entries.

## Failure Modes
- Unmatched reference: hold in suspense account and alert operations.
- Duplicate inbound transfer: detect and prevent double credit.
- Returns or reversals: create negative ledger entry and notify user.
- Compliance hold: freeze funds until cleared.

## Test Plan
- Sandbox end-to-end flows per rail.
- Return and reversal cases where applicable.
- Reconciliation vs bank statement and ledger.
