# CORE-042 to CORE-047 Pre-Trade Validation Design

Status: Draft

## Purpose
Define synchronous validation checks prior to matching.

## Validation Pipeline
- Gateway performs auth and rate limit.
- Risk service evaluates account and instrument checks.
- Only validated commands are sequenced and enqueued into the SPSC ring.

## Balance and Margin (CORE-042)
- Spot: check available balance for notional + fees.
- Derivatives: check initial margin requirement and available collateral.

## Position Limits (CORE-043)
- Enforce max position size per instrument and account tier.
- Reject orders that would exceed limit after fill.

## Price Bands and Circuit Breakers (CORE-044)
- Validate order price vs reference price bands.
- Use configurable bands; reject if outside.
- If circuit breaker active, reject all new orders for the pair.

## Rate Limits (CORE-045)
- Per-account and per-IP order submission limits.
- Apply burst and sustained rate buckets.

## Account Status (CORE-046)
- Block orders for suspended, restricted, or insufficient KYC tier accounts.
- Allow cancel-only mode when configured.

## Risk Parameter Checks (CORE-047)
- Enforce max order size, max leverage, max open interest contribution.
- Validate order type compatibility with instrument.

## Failure Modes
- Stale account cache: reject with retryable error.
- Risk service unavailable: gateway rejects with explicit reason.

## Test Plan
- Negative tests for each validation rule.
- Load tests for rate limit behavior.
- Stale cache simulation with forced refresh.
