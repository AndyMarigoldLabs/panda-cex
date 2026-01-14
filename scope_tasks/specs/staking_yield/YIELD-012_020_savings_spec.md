# YIELD-012 to YIELD-020 Savings Products Specification

Status: Draft

## Purpose
Define savings products including flexible, fixed-term, dual investment, and structured products.

## Goals
- Product framework for multiple savings types.
- Configurable limits and tiered interest.

## Non-Goals
- Marketing content and user UI.

## Savings Products
- Flexible savings (YIELD-012).
- Fixed-term deposits (YIELD-013).
- Dual investment (YIELD-014).
- Range accrual (YIELD-015).
- Structured products framework (YIELD-016).

## Limits and Rates
- Subscription limits per product (YIELD-017).
- Tiered interest rules (YIELD-018).
- Auto-subscription rules (YIELD-019).
- Principal protection options (YIELD-020).

## Failure Modes
- Rate config missing: fail closed and alert.

## Test Plan
- Interest calculation tests per product.
- Subscription limit enforcement tests.
