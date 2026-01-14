# WAL-024 to WAL-030 Per-Asset Configuration Specification

Status: Draft

## Purpose
Define per-asset configuration parameters for deposits, withdrawals, and eligibility.

## Goals
- Configurable asset parameters with audit trails.
- Enforcement at API and execution layers.

## Non-Goals
- UI configuration screens.

## Deposit and Withdrawal Limits (WAL-024)
- Minimum and maximum amounts per asset.
- Separate limits for retail and institutional tiers.

## Confirmation Requirements (WAL-025)
- Confirmations per asset and amount size.
- Dynamic adjustment under network stress.

## Decimal Precision (WAL-026)
- Define asset precision for balances and orders.
- Enforce rounding rules on credits and debits.

## Trading Pair Eligibility (WAL-027)
- Enable or disable assets for trading pairs.
- Block pair creation if asset is inactive.

## Margin Eligibility (WAL-028)
- Mark assets as collateral or borrowable.
- Apply haircuts and risk weights.

## Staking Eligibility (WAL-029)
- Mark assets eligible for staking or savings products.

## Withdrawal Networks (WAL-030)
- Allow multiple networks per asset with status flags.

## Failure Modes
- Misconfigured limits: fail closed and alert.
- Network outage: disable withdrawals for that network.

## Test Plan
- Negative tests for limit enforcement.
- Precision and rounding tests.
- Network switch and status tests.
