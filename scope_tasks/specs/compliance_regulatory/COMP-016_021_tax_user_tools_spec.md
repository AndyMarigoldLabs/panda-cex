# COMP-016 to COMP-021 Tax Reporting User Tools Specification

Status: Draft

## Purpose
Define user-facing tax exports, cost basis, tax lots, and integrations.

## Goals
- Accurate tax reporting data for users.
- Support common cost basis methods.

## Non-Goals
- Tax advice or jurisdiction-specific guidance.

## Transaction History Export (COMP-016)
- Export trades, deposits, withdrawals, fees, and rewards.

## Cost Basis Methods (COMP-017)
- FIFO, LIFO, HIFO, and average cost.

## Tax Lot Tracking (COMP-018)
- Track lots per asset with acquisition date and cost.

## Gains and Losses (COMP-019)
- Calculate realized gains and losses per sale.

## Form 8949 (COMP-020)
- Generate US Form 8949 with required fields.

## Tax Software Integrations (COMP-021)
- Export formats for TurboTax and CoinTracker.

## Failure Modes
- Missing price data: use last known price and flag.

## Test Plan
- Sample portfolio reconciliation tests.
- Export format validation tests.
