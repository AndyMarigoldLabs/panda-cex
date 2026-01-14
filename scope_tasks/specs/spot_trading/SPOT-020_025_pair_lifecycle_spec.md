# SPOT-020 to SPOT-025 Trading Pair Lifecycle Specification

Status: Draft

## Purpose
Define listing, launch, maintenance, delisting, and parameter change workflows for trading pairs.

## Goals
- Controlled lifecycle with audit trails and approvals.
- Clear customer notifications for changes.

## Non-Goals
- Asset listing policy details (handled in wallet lifecycle).

## Listing Policy (SPOT-020)
- Metadata required for base and quote assets.
- Risk and compliance review requirements.

## Listing Workflow (SPOT-021)
- Intake and approvals recorded with timestamps.

## Launch Checklist (SPOT-022)
- Configuration rollout gated by checklist completion.

## Delisting (SPOT-023)
- Halt trading and cancel orders.
- Provide notice prior to delisting.

## Maintenance Windows (SPOT-024)
- Scheduled halts with notifications and status updates.

## Parameter Change Audits (SPOT-025)
- Versioned config changes with audit history.

## Failure Modes
- Incomplete approvals block launch.
- Notification failure triggers escalation.

## Test Plan
- Workflow state transition tests.
- Parameter change audit tests.
