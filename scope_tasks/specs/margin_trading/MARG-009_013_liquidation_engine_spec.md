# MARG-009 to MARG-013 Liquidation Engine Specification

Status: Draft

## Purpose
Define liquidation warnings, execution strategies, insurance fund, and ADL.

## Goals
- Predictable liquidation workflow.
- Minimize losses via staged liquidation.
- Transparent use of insurance fund and ADL.

## Non-Goals
- Insurance fund funding mechanisms.

## Margin Call Notifications (MARG-009)
- Trigger warning when margin ratio crosses threshold.
- Deliver via email, push, and SMS.

## Limit Reduction (MARG-010)
- Attempt partial liquidation using limit orders.
- Cancel if not filled within time window.

## Forced Liquidation (MARG-011)
- Execute at bankruptcy price when necessary.
- Use market or aggressive limit orders.

## Insurance Fund (MARG-012)
- Cover shortfall after liquidation.
- Track fund balances and usage.

## ADL Execution (MARG-013)
- Trigger ADL if insurance fund insufficient.
- Execute on ranked accounts.

## Failure Modes
- Market illiquidity: widen liquidation slippage limits.
- Notification failure: log and continue.

## Test Plan
- Liquidation path tests for limit and forced routes.
- Insurance fund usage and depletion tests.
- ADL trigger and ranking tests.
