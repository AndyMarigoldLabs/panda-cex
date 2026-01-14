# DERIV-012 to DERIV-018 Dated Futures Specification

Status: Draft

## Purpose
Define futures contracts with weekly, bi-weekly, monthly, and quarterly expiries, plus settlement and rollover.

## Goals
- Support multiple expiry cadences.
- Clear settlement and delivery rules.

## Non-Goals
- Physical delivery custody ops (handled separately).

## Expiries
- Weekly (DERIV-012)
- Bi-weekly (DERIV-013)
- Monthly (DERIV-014)
- Quarterly (DERIV-015)

## Settlement
- Cash settlement at index price (DERIV-016).
- Physical delivery option (DERIV-017) if enabled.

## Auto-Rollover (DERIV-018)
- Optional position rollover to next contract with user opt-in.

## Failure Modes
- Settlement data unavailable: delay settlement and alert.

## Test Plan
- Expiry scheduling tests.
- Settlement price accuracy tests.
- Auto-rollover opt-in behavior.
