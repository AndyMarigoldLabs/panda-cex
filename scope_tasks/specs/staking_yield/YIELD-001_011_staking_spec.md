# YIELD-001 to YIELD-011 Staking Products Specification

Status: Draft

## Purpose
Define staking products, reward distribution, compounding, and withdrawal rules.

## Goals
- Support flexible and locked staking terms.
- Deterministic reward accrual and distribution.
- Clear penalty rules for early unstake.

## Non-Goals
- Validator node operations or chain governance participation.

## Staking Products
- Flexible staking (YIELD-001): no lock, daily rewards.
- Locked terms (YIELD-002..YIELD-005): 30, 60, 90, 180 days.
- Auto-compound option (YIELD-006).

## Reward Distribution (YIELD-007)
- Daily distribution based on stake amount and term.
- Snapshot balances at fixed cutoffs.

## History and Export (YIELD-008)
- Record staking events and reward history.
- Export in CSV for user reporting.

## APY Calculator (YIELD-009)
- Display estimated APY per product and term.

## Early Unstake (YIELD-010)
- Penalty applied to rewards and optionally principal.

## Stake Splitting (YIELD-011)
- Allow partial withdrawals and split positions.

## Failure Modes
- Reward distribution job failure: retry and reconcile.

## Test Plan
- Reward accrual and distribution tests.
- Early unstake penalty tests.
- Partial withdrawal scenarios.
