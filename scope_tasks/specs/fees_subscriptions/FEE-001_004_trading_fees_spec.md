# FEE-001 to FEE-004 Trading Fees Specification

Status: Draft

## Purpose
Define fee tiers and maker/taker fee calculations for spot and futures.

## Goals
- Clear fee tiers with thresholds.
- Consistent fee calculation across products.

## Non-Goals
- Fee discount programs (handled separately).

## Spot Fees (FEE-001, FEE-002)
- Tier model based on 30-day volume and holdings.
- Maker and taker fees per tier.

## Futures Fees (FEE-003, FEE-004)
- Separate tier model for futures.
- Maker and taker fees per tier.

## Failure Modes
- Missing tier config: fail closed and alert.

## Test Plan
- Fee calculation tests per tier.
- Threshold boundary tests.
