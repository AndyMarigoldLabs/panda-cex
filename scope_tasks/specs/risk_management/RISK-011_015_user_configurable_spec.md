# RISK-011 to RISK-015 User Configurable Risk Controls Specification

Status: Draft

## Purpose
Define user-configurable limits and controls for trading and withdrawals.

## Goals
- Allow users to set risk limits with audit trails.
- Enforce limits across API and engine.

## Non-Goals
- Full account security settings UI.

## Controls
- Daily loss limits (RISK-011).
- Position size limits (RISK-012).
- Leverage restrictions (RISK-013).
- Trading kill switch (RISK-014).
- Withdrawal cooling periods (RISK-015).

## Failure Modes
- Limit update conflict: require reauthentication.

## Test Plan
- Limit enforcement tests.
- Kill switch behavior tests.
