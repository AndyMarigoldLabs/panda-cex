# PAY-037 to PAY-042 Crypto Withdrawals Specification

Status: Draft

## Purpose
Define on-chain withdrawal flow, fee estimation, address validation, address book, and large withdrawal review.

## Goals
- Secure signing and broadcast with audit logs.
- Clear controls for new addresses and large amounts.

## Non-Goals
- HSM or MPC key storage design.

## On-Chain Withdrawal (PAY-037)
- Validate request, reserve funds, and sign transaction.
- Broadcast and monitor confirmations.

## Network Fee Estimation (PAY-038)
- Estimate fees based on mempool and target confirmation times.
- Fallback to conservative defaults on estimator failure.

## Address Validation (PAY-039)
- Validate chain-specific address formats and checksums.

## Address Book (PAY-040)
- CRUD with audit log and allowlist enforcement.

## New Address Locks (PAY-041)
- Apply cooling period before first withdrawal.

## Large Withdrawal Review (PAY-042)
- Route to manual review with SLA.

## Failure Modes
- Broadcast failure triggers retry with new fee.
- Invalid address blocks withdrawal.

## Test Plan
- Withdrawal lifecycle tests with network simulation.
- Fee estimator regression tests.
- Manual review workflow tests.
