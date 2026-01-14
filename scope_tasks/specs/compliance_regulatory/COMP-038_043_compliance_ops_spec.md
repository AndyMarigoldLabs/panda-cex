# COMP-038 to COMP-043 Compliance Operations Tooling Specification

Status: Draft

## Purpose
Define compliance case management, evidence collection, and policy management tooling.

## Goals
- Consistent case tracking with SLA rules.
- Secure evidence storage and regulator access.

## Non-Goals
- Full UI design details.

## Case Model (COMP-038)
- Case states, SLA timers, and assignment rules.

## Case Management UI (COMP-039)
- Alert triage, SAR or CTR workflows, and approvals.

## Evidence Collection (COMP-040)
- Centralized storage with retention and RBAC.

## Regulator Data Room (COMP-041)
- Scoped access and activity logging.

## Policy Management (COMP-042)
- Track policy versions and attestations.

## Audit Evidence Packaging (COMP-043)
- Export tooling for audits with checksums.

## Failure Modes
- Evidence upload failure: retry and alert.

## Test Plan
- Case workflow tests.
- Evidence access and export tests.
