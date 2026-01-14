# DERIV-036 to DERIV-042 Derivatives Risk Management Specification

Status: Draft

## Purpose
Define derivatives-specific risk limits and circuit breakers.

## Goals
- Enforce account and market-wide risk limits.
- Provide reduce-only modes for stability.

## Non-Goals
- Full enterprise risk platform integration.

## Risk Controls
- Per-account position limits (DERIV-036).
- Open interest limits (DERIV-037).
- Concentration limits (DERIV-038).
- Price band circuit breakers (DERIV-039).
- Trading halt triggers (DERIV-040).
- Reduce-only trading mode (DERIV-041).
- Market-wide circuit breakers (DERIV-042).

## Failure Modes
- Limit config missing: fail closed and alert.

## Test Plan
- Limit enforcement tests.
- Circuit breaker activation tests.
