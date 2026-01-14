# RISK-016 to RISK-020 Platform Enforced Risk Controls Specification

Status: Draft

## Purpose
Define platform-enforced risk limits for margin, positions, orders, and rate limits.

## Goals
- Hard limits with clear rejection reasons.
- Consistent enforcement across services.

## Non-Goals
- User-level configurable limits (handled elsewhere).

## Controls
- Margin requirement enforcement (RISK-016).
- Platform position limits (RISK-017).
- Open order limits (RISK-018).
- API rate limits (RISK-019).
- Concurrent session limits (RISK-020).

## Failure Modes
- Limit config missing: fail closed and alert.

## Test Plan
- Hard limit enforcement tests.
- Rate limit threshold tests.
