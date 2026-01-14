# WAL-012 to WAL-016 Wallet Operations Specification

Status: Draft

## Purpose
Define automated and manual wallet operations for rebalancing, sweeps, and chain-specific maintenance.

## Goals
- Keep hot wallet balances within target bands.
- Optimize UTXO and gas usage.
- Prevent nonce conflicts and stuck transactions.

## Non-Goals
- Custody key management design (covered elsewhere).

## Hot Wallet Rebalancing (WAL-012)
- Maintain target balance ranges per asset.
- Trigger top-ups from warm wallets based on thresholds.

## Sweep and UTXO Consolidation (WAL-013, WAL-014)
- Consolidate UTXOs during low-fee windows.
- Avoid creating dust and excessive fee overhead.

## Gas Management (WAL-015)
- Maintain native token balances for EVM gas fees.
- Auto-top-up gas wallets with guardrails.

## Nonce Management (WAL-016)
- Track pending nonces per address.
- Queue and replace transactions when needed.

## Failure Modes
- Fee spike: pause sweeps and rebalancing.
- Stuck transaction: replace with higher fee.
- Nonce gap: reconcile and requeue.

## Test Plan
- Rebalancing threshold tests.
- Sweep and consolidation simulation.
- Nonce conflict and replace tests.
