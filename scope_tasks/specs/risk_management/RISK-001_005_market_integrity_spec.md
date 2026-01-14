# RISK-001 to RISK-005 Market Integrity Specification

Status: Draft

## Purpose
Define detection rules for market abuse and abnormal trading activity.

## Goals
- Detect wash trading, spoofing, manipulation, and collusion.
- Create auditable alerts and case workflows.

## Non-Goals
- Full compliance case management tooling.

## Detection Rules
- Wash trading detection (RISK-001).
- Spoofing and layering (RISK-002).
- Manipulation monitoring (RISK-003).
- Unusual activity alerts (RISK-004).
- Cross-account collusion heuristics (RISK-005).

## Failure Modes
- Data delay: mark alerts as partial and retry.

## Test Plan
- Backtests on historical data.
- Alert generation tests with synthetic scenarios.
