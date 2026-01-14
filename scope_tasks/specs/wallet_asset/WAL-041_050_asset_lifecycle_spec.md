# WAL-041 to WAL-050 Asset Lifecycle Management Specification

Status: Draft

## Purpose
Define listing, review, launch, delisting, and status management for assets and networks.

## Goals
- Controlled lifecycle with audit trails.
- Clear operational gates and communication triggers.

## Non-Goals
- Market making or listing fee policies.

## Listing Policy and Intake (WAL-041, WAL-042)
- Checklist includes technical, legal, and risk requirements.
- Intake captures documentation and requester identity.

## Review Workflow (WAL-043)
- Multi-team approvals with timestamps.
- State machine: submitted, in_review, approved, rejected.

## Launch Readiness (WAL-044)
- Go-live checklist must be complete before enabling deposits or trading.

## Delisting (WAL-045 to WAL-047)
- Defined criteria and timelines.
- Halt trading, cancel orders, and move to withdrawal-only state.

## Status Model (WAL-048)
- Flags per asset and network: deposit_enabled, withdraw_enabled, trading_enabled.

## Maintenance Scheduling (WAL-049)
- Schedule windows with approvals and conflict checks.

## Status Propagation (WAL-050)
- Publish status to API, UI, and status page within SLA.

## Failure Modes
- Incomplete approvals: block go-live.
- Missed notice: trigger compliance alert.

## Test Plan
- Workflow state transition tests.
- Status propagation and SLA tests.
- Delisting checklist and notice triggers.
