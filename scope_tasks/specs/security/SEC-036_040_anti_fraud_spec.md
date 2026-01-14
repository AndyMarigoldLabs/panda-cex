# SEC-036 to SEC-040 Anti-Fraud Specification

Status: Draft

## Purpose
Define fraud detection and prevention controls across deposits and withdrawals.

## Goals
- Risk scoring with explainable decisions.
- Privacy-aware device and IP signals.

## Non-Goals
- Model training details.

## Controls
- Fraud scoring integration (SEC-036).
- Behavioral analytics for fraud detection (SEC-037).
- Device fingerprinting service (SEC-038).
- IP reputation checks (SEC-039).
- Velocity checks across deposits and withdrawals (SEC-040).

## Failure Modes
- Fraud service outage: fallback to conservative rules.

## Test Plan
- Scoring threshold tests.
- Velocity rule and alert tests.
