# WAL-031 to WAL-040 Internal Transfers Specification

Status: Draft

## Purpose
Define internal transfer flows between accounts, users, and wallet types.

## Goals
- Atomic, idempotent transfers with audit logging.
- Low-latency settlement for internal movement.

## Non-Goals
- External transfer rails or blockchain withdrawals.

## Transfer Types
- Own accounts and sub-accounts (WAL-031).
- Transfers to other platform users (WAL-032).
- Spot to margin or futures wallet moves (WAL-033, WAL-034).
- Transfers to staking or savings products (WAL-035).

## Instant Settlement (WAL-036)
- Internal ledger updates are immediate after validation.

## Zero-Fee Policy (WAL-037)
- Default to zero fees for internal transfers.

## Transfer Notes (WAL-038)
- Optional memo field with length limits.

## Scheduled and Recurring (WAL-039, WAL-040)
- Support one-time scheduled and recurring transfer rules.
- Allow cancellation and modification prior to execution.

## Failure Modes
- Insufficient balance: reject with reason.
- Duplicate request: idempotent response.

## Test Plan
- Atomicity and idempotency tests.
- Scheduled and recurring execution tests.
- Wallet type transfer validation tests.
