# WAL-051 to WAL-062 Ledger and Settlement Specification

Status: Draft

## Purpose
Define ledger schema, posting rules, settlement flows, and integrity checks.

## Goals
- Double-entry ledger with strict validation.
- Idempotent postings and reversible adjustments.
- Reliable snapshots and reconciliation outputs.

## Non-Goals
- Full accounting integration with ERP systems.

## Ledger Schema (WAL-051)
- Chart of accounts by asset, liability, revenue, and fee accounts.
- Immutable journal entries with references to source events.

## Ledger Service (WAL-052)
- Posting API validates balanced entries and account existence.

## Idempotent Posting (WAL-053)
- Idempotency keys for all postings.
- Duplicate requests return original response.

## Reversals and Adjustments (WAL-054)
- Offset entries with approvals and audit logs.

## Balance Snapshots (WAL-055)
- Scheduled snapshots for balances and historical queries.

## Trade and Fee Postings (WAL-056, WAL-057)
- Spot trade settlement posts base and quote legs.
- Fees posted to revenue and fee accounts.

## Margin and Derivatives Postings (WAL-058, WAL-059)
- Margin interest accrual postings on schedule.
- Funding and liquidation postings for derivatives.

## Staking Rewards (WAL-060)
- Reward postings aligned with staking engine events.

## Exports and Reconciliation (WAL-061)
- Export endpoints for CSV and reconciliation views.

## Integrity Checks (WAL-062)
- Daily trial balance and invariant checks with alerting.

## Failure Modes
- Imbalanced entry: reject and alert.
- Snapshot failure: retry and alert.

## Test Plan
- Posting validation unit tests.
- Reversal and adjustment workflow tests.
- Trial balance checks with injected errors.
