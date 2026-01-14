# Compliance and Regulatory

## Regulatory Framework
- [x] COMP-001 Implement jurisdiction configuration for licensing requirements.
  - AC: Rules codified with legal signoff and jurisdictional tests.
  - Spec draft (COMP-001..COMP-004, COMP-035..COMP-037): scope_tasks/specs/compliance_regulatory/COMP-001_004_035_037_regulatory_framework_spec.md
- [x] COMP-002 Implement geofencing and feature gating by jurisdiction.
  - AC: Rules codified with legal signoff and jurisdictional tests.
- [x] COMP-003 Implement license and registration document tracking in admin.
  - AC: Rules codified with legal signoff and jurisdictional tests.
- [x] COMP-004 Implement regulatory reporting data export pipelines.
  - AC: Rules codified with legal signoff and jurisdictional tests.
- [x] COMP-035 Build regional compliance requirement matrix (US, EU, UK, SG, JP, HK, UAE, AU).
  - AC: Rules codified with legal signoff and jurisdictional tests.
- [x] COMP-036 Implement region-specific compliance flags and enforcement rules.
  - AC: Rules codified with legal signoff and jurisdictional tests.
- [x] COMP-037 Implement GDPR-ready data access and deletion workflows for EU users.
  - AC: Rules codified with legal signoff and jurisdictional tests.

## AML/CFT Program
- [x] COMP-005 Implement CDD workflow triggers and data collection.
  - AC: Workflow logged end-to-end with SLA timers and evidence retention.
  - Spec draft (COMP-005..COMP-010): scope_tasks/specs/compliance_regulatory/COMP-005_010_aml_cft_program_spec.md
- [x] COMP-006 Implement EDD workflow triggers and approvals.
  - AC: Workflow logged end-to-end with SLA timers and evidence retention.
- [x] COMP-007 Implement ongoing monitoring schedules and re-screening.
  - AC: Workflow logged end-to-end with SLA timers and evidence retention.
- [x] COMP-008 Implement SAR filing workflow support.
  - AC: Workflow logged end-to-end with SLA timers and evidence retention.
- [x] COMP-009 Implement CTR filing workflow support.
  - AC: Workflow logged end-to-end with SLA timers and evidence retention.
- [x] COMP-010 Implement Travel Rule data exchange support.
  - AC: Workflow logged end-to-end with SLA timers and evidence retention.

## Transaction Monitoring
- [x] COMP-011 Implement real-time transaction screening pipeline.
  - AC: Alerts generated in real time with case linkage and review metrics.
  - Spec draft (COMP-011..COMP-015): scope_tasks/specs/compliance_regulatory/COMP-011_015_transaction_monitoring_spec.md
- [x] COMP-012 Integrate blockchain analytics into monitoring alerts.
  - AC: Alerts generated in real time with case linkage and review metrics.
- [x] COMP-013 Implement behavior analytics scoring.
  - AC: Alerts generated in real time with case linkage and review metrics.
- [x] COMP-014 Implement pattern detection rules engine.
  - AC: Alerts generated in real time with case linkage and review metrics.
- [x] COMP-015 Implement alert investigation workflow and case management.
  - AC: Alerts generated in real time with case linkage and review metrics.

## Tax Reporting - User Tools
- [x] COMP-016 Implement transaction history export for tax use.
  - AC: Reports reconcile to ledger and exports validated with samples.
  - Spec draft (COMP-016..COMP-021): scope_tasks/specs/compliance_regulatory/COMP-016_021_tax_user_tools_spec.md
- [x] COMP-017 Implement cost basis methods (FIFO, LIFO, HIFO, average).
  - AC: Reports reconcile to ledger and exports validated with samples.
- [x] COMP-018 Implement tax lot tracking service.
  - AC: Reports reconcile to ledger and exports validated with samples.
- [x] COMP-019 Implement gains/losses reporting.
  - AC: Reports reconcile to ledger and exports validated with samples.
- [x] COMP-020 Implement Form 8949 generation for US users.
  - AC: Reports reconcile to ledger and exports validated with samples.
- [x] COMP-021 Integrate with tax software providers (TurboTax, CoinTracker).
  - AC: Reports reconcile to ledger and exports validated with samples.

## Tax Reporting - Platform
- [x] COMP-022 Implement 1099 reporting pipeline for US.
  - AC: Reports conform to statutory schemas and reconciliation tests pass.
  - Spec draft (COMP-022..COMP-025): scope_tasks/specs/compliance_regulatory/COMP-022_025_tax_platform_spec.md
- [x] COMP-023 Implement DAC7/DAC8 reporting pipeline for EU.
  - AC: Reports conform to statutory schemas and reconciliation tests pass.
- [x] COMP-024 Implement CRS reporting pipeline.
  - AC: Reports conform to statutory schemas and reconciliation tests pass.
- [x] COMP-025 Implement jurisdiction-specific reporting adapters.
  - AC: Reports conform to statutory schemas and reconciliation tests pass.

## Audit and Compliance
- [x] COMP-026 Implement complete audit trail across trading, wallet, and account events.
  - AC: Immutable logs, access controls, and exports validated.
  - Spec draft (COMP-026..COMP-030): scope_tasks/specs/compliance_regulatory/COMP-026_030_audit_compliance_spec.md
- [x] COMP-027 Implement immutable event logging and retention policies.
  - AC: Immutable logs, access controls, and exports validated.
- [x] COMP-028 Implement compliance report generation.
  - AC: Immutable logs, access controls, and exports validated.
- [x] COMP-029 Implement compliance dashboards for internal teams.
  - AC: Immutable logs, access controls, and exports validated.
- [x] COMP-030 Implement regulator access portals with scoped access.
  - AC: Immutable logs, access controls, and exports validated.

## Proof of Reserves
- [x] COMP-031 Implement periodic reserve attestations workflow.
  - AC: Proofs verifiable externally and reserves reconcile to ledger.
  - Spec draft (COMP-031..COMP-034): scope_tasks/specs/compliance_regulatory/COMP-031_034_proof_of_reserves_spec.md
- [x] COMP-032 Implement Merkle tree proof generation.
  - AC: Proofs verifiable externally and reserves reconcile to ledger.
- [x] COMP-033 Implement third-party audit data export.
  - AC: Proofs verifiable externally and reserves reconcile to ledger.
- [x] COMP-034 Implement real-time reserve tracking dashboard.
  - AC: Proofs verifiable externally and reserves reconcile to ledger.

## Compliance Operations Tooling
- [x] COMP-038 Define compliance case model, states, and SLA rules.
  - AC: Documented and approved by compliance/legal with versioning.
  - Spec draft (COMP-038..COMP-043): scope_tasks/specs/compliance_regulatory/COMP-038_043_compliance_ops_spec.md
- [x] COMP-039 Implement case management UI for alerts and SAR/CTR workflows.
  - AC: RBAC enforced with audit logs and evidence retention.
- [x] COMP-040 Implement evidence collection pipeline and storage with retention.
  - AC: RBAC enforced with audit logs and evidence retention.
- [x] COMP-041 Implement regulator data room access controls and activity logging.
  - AC: RBAC enforced with audit logs and evidence retention.
- [x] COMP-042 Implement compliance policy management and attestation tracking.
  - AC: RBAC enforced with audit logs and evidence retention.
- [x] COMP-043 Implement audit evidence packaging and export tooling.
  - AC: RBAC enforced with audit logs and evidence retention.
