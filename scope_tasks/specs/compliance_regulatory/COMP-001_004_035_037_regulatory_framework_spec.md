# COMP-001 to COMP-004 and COMP-035 to COMP-037 Regulatory Framework Specification

Status: Draft

## Purpose
Define jurisdiction configuration, geofencing, licensing tracking, regulatory reporting, and region-specific compliance controls.

## Goals
- Encode jurisdiction rules with legal signoff and auditability.
- Enforce region-based feature gating and data handling.
- Maintain licensing and reporting readiness.

## Non-Goals
- Selection of legal counsel or regulators.
- Drafting legal policy language.

## Jurisdiction Configuration (COMP-001)
- Configurable rules per region for allowed products, limits, and KYC tiers.
- Versioned rules with approval workflow.

## Geofencing and Feature Gating (COMP-002)
- Enforce geofencing via IP, residency, and document country signals.
- Provide override workflow with approval and audit logs.

## License and Registration Tracking (COMP-003)
- Store license documents, renewal dates, and scope by region.
- Notify on upcoming renewals and expiries.

## Regulatory Reporting Exports (COMP-004)
- Scheduled export pipelines with retention and audit logs.
- Secure delivery via SFTP or API.

## Regional Requirement Matrix (COMP-035)
- Matrix covering US, EU, UK, SG, JP, HK, UAE, AU.
- Tracks licensing, reporting, and data handling requirements.

## Region-Specific Flags (COMP-036)
- Feature flags by region for products and limits.
- Enforcement at API gateway and service layer.

## GDPR Workflows (COMP-037)
- Data access and deletion requests with SLA tracking.
- Legal hold exceptions and immutable audit trail.

## Failure Modes
- Missing region config: fail closed and alert.
- Conflicting rules: apply most restrictive policy.

## Test Plan
- Jurisdiction rule enforcement tests.
- Geofencing and override workflow tests.
- GDPR access and deletion request tests.
