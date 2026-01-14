# MARG-001 to MARG-005 Margin Modes Specification

Status: Draft

## Purpose
Define cross and isolated margin modes, wallet structures, transfers, and liquidation behavior.

## Goals
- Clear separation of cross and isolated margin mechanics.
- Deterministic liquidation rules per mode.
- Accurate margin transfers and balance accounting.

## Non-Goals
- Derivatives liquidation specifics (handled in derivatives spec).

## Cross Margin (MARG-001)
- Shared margin wallet across positions.
- Equity = total assets - liabilities.
- Margin available based on portfolio risk.

## Auto Transfers (MARG-002)
- Auto-transfer from spot to margin wallet when enabled.
- Transfer limits and opt-in controls.

## Cross Liquidation (MARG-003)
- Portfolio liquidation triggered when maintenance margin breached.
- Liquidate positions in priority order by risk contribution.

## Isolated Margin (MARG-004)
- Dedicated margin allocation per position.
- Transfers between spot and isolated wallets supported.

## Isolated Liquidation (MARG-005)
- Position-level liquidation when position margin falls below MMR.

## Failure Modes
- Insufficient collateral: reject new margin positions.
- Transfer failure: block new orders and alert.

## Test Plan
- Margin balance calculations for both modes.
- Liquidation trigger tests for cross and isolated.
- Auto-transfer opt-in and limits.
