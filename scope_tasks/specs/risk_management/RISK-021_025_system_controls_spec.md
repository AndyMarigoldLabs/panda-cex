# RISK-021 to RISK-025 System Risk Controls Specification

Status: Draft

## Purpose
Define system-level controls for wallet exposure, rebalancing, time locks, and insurance reporting.

## Goals
- Limit systemic exposure with guardrails.
- Provide reporting and alerts for breaches.

## Non-Goals
- Wallet operations implementation details.

## Controls
- Hot wallet exposure limits (RISK-021).
- Rebalancing guardrails (RISK-022).
- Multi-signature requirements by tier (RISK-023).
- Time-locked withdrawals for large amounts (RISK-024).
- Insurance fund accounting and reporting (RISK-025).

## Failure Modes
- Limit breach: trigger alerts and block further activity.

## Test Plan
- Guardrail enforcement tests.
- Reporting accuracy checks.
