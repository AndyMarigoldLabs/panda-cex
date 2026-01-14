# SPOT-001 to SPOT-007 Trading Pair Configuration Specification

Status: Draft

## Purpose
Define trading pair registry, tick and lot sizes, notional limits, price bands, and category tags.

## Goals
- Central registry for pair configuration and validation.
- Deterministic enforcement of order constraints.

## Non-Goals
- Market making or liquidity configuration.

## Trading Pair Registry (SPOT-001)
- Base and quote assets with unique pair symbol.
- Pair status: active, halted, delisted.

## Tick Size (SPOT-002)
- Price increments per pair.
- Enforced on order placement and amendments.

## Lot Size (SPOT-003)
- Quantity increments per pair.
- Enforced on order placement and amendments.

## Minimum Notional (SPOT-004)
- Order notional must meet minimum threshold.

## Maximum Order Size (SPOT-005)
- Max quantity or notional per order.

## Price Bands (SPOT-006)
- Limit orders must be within dynamic or static bands.

## Pair Categories (SPOT-007)
- Tags for BTC, ETH, stablecoin, fiat, innovation.
- Used for UI grouping and risk rules.

## Failure Modes
- Invalid pair config prevents activation.
- Out-of-band price results in rejection.

## Test Plan
- Validation tests for tick, lot, and notional.
- Band enforcement tests.
