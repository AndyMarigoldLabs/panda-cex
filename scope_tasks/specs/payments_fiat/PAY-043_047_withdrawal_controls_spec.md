# PAY-043 to PAY-047 Withdrawal Controls Specification

Status: Draft

## Purpose
Define limits, cooling periods, and review workflows for withdrawals.

## Goals
- Enforce tier-based limits with audit logs.
- Provide manual review and suspicious activity holds.

## Limits (PAY-043, PAY-044)
- Daily, monthly, and per-transaction limits per tier and rail.
- Limits enforced at API and execution layers.

## Cooling Periods (PAY-045)
- Cooling period for new withdrawal addresses or beneficiaries.

## Manual Review (PAY-046)
- Queue with SLA, approvals, and dual control.

## Suspicious Activity Holds (PAY-047)
- Triggered by risk signals or AML rules.
- Requires compliance release.

## Failure Modes
- Limit misconfiguration: fail closed with alert.
- Review backlog: auto-throttle new withdrawals.

## Test Plan
- Limit enforcement across tiers.
- Cooling period and override tests.
- Manual review queue processing.
