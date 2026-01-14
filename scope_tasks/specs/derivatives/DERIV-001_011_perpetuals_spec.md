# DERIV-001 to DERIV-011 Perpetual Futures Specification

Status: Draft

## Purpose
Define perpetual contract types, funding mechanics, mark price, and manipulation resistance.

## Goals
- Support linear, inverse, and quanto perpetuals.
- Deterministic funding calculation with caps.
- Stable mark price for liquidation and risk.

## Non-Goals
- Liquidation engine design (covered in margin spec).

## Contract Types
- Linear (USDT-margined) (DERIV-001): PnL in quote currency.
- Inverse (coin-margined) (DERIV-002): PnL in base asset.
- Quanto (DERIV-003): PnL in a third currency.

## Funding
- Scheduler (DERIV-004): 8-hour cadence with countdown feed.
- Interest rate component (DERIV-005): configurable per instrument.
- Premium or discount component (DERIV-006): based on index vs mark.
- Caps and floors (DERIV-007): bounded funding rates.
- Funding countdown feed (DERIV-008): publish time to next funding.

## Mark and Index Price
- Index aggregation (DERIV-009): multi-venue weighted index.
- Mark price smoothing (DERIV-010): moving average or EMA.
- Manipulation resistance (DERIV-011): outlier filtering and clamp.

## Failure Modes
- Index feed outage: drop venue and renormalize weights.
- Funding scheduler drift: correct to next interval and audit.

## Test Plan
- Funding calculation tests with sample data.
- Mark price smoothing and clamp tests.
- Countdown feed accuracy.
