# COMP-005 to COMP-010 AML and CFT Program Specification

Status: Draft

## Purpose
Define CDD, EDD, monitoring schedules, SAR and CTR workflows, and Travel Rule support.

## Goals
- End-to-end AML workflows with evidence retention.
- Consistent case tracking and approvals.

## Non-Goals
- Vendor selection for screening or Travel Rule messaging.

## CDD and EDD Triggers
- CDD triggers on account creation and tier upgrades (COMP-005).
- EDD triggers on high risk signals and thresholds (COMP-006).

## Ongoing Monitoring (COMP-007)
- Scheduled re-screening and periodic review.
- Triggered reviews on profile changes or alerts.

## SAR and CTR (COMP-008, COMP-009)
- Case workflow with approvals and filing deadlines.
- Evidence collection and audit trail.

## Travel Rule (COMP-010)
- Data exchange support with required fields and encryption.
- Support counterparty validation and fallback.

## Failure Modes
- Screening provider outage: queue and retry with alerting.
- Missing evidence: block case closure.

## Test Plan
- Trigger and escalation tests.
- SAR and CTR workflow simulations.
- Travel Rule payload validation tests.
