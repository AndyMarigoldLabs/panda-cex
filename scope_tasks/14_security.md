# Security

## Platform Security - Secure Development
- [x] SEC-001 Implement security-first design review checklist for new services.
  - AC: Checklist approved, required for launch, and evidenced in at least one review.
  - Spec draft (SEC-001..SEC-007): scope_tasks/specs/security/SEC-001_007_secure_development_spec.md
- [x] SEC-002 Implement threat modeling process and templates.
  - AC: Templates published and at least one model completed with signoff.
- [x] SEC-003 Implement mandatory code review rules for security-critical changes.
  - AC: Branch protections enforced and bypass attempts blocked with audit logs.
- [x] SEC-004 Integrate SAST scanning into CI.
  - AC: Scans run in CI/staging; high/critical findings block release with reports archived.
- [x] SEC-005 Integrate DAST scanning into staging pipeline.
  - AC: Scans run in CI/staging; high/critical findings block release with reports archived.
- [x] SEC-006 Integrate dependency scanning into CI.
  - AC: Scans run in CI/staging; high/critical findings block release with reports archived.
- [x] SEC-007 Integrate container image scanning into CI/CD.
  - AC: Scans run in CI/staging; high/critical findings block release with reports archived.

## Platform Security - Application
- [x] SEC-008 Implement input validation standards and shared validators.
  - AC: Validators used across services; OWASP input tests pass.
  - Spec draft (SEC-008..SEC-013): scope_tasks/specs/security/SEC-008_013_application_security_spec.md
- [x] SEC-009 Implement output encoding standards for user-generated content.
  - AC: Encoding applied to user content; XSS tests pass.
- [x] SEC-010 Implement CSRF protection for web endpoints.
  - AC: CSRF defenses enforced and validated with automated tests.
- [x] SEC-011 Implement security headers baseline (CSP, HSTS, XFO).
  - AC: Headers validated via automated checks and baseline documented.
- [x] SEC-012 Implement application rate limiting policies.
  - AC: Per-endpoint limits enforced with alerts and override approvals.
- [x] SEC-013 Schedule regular penetration testing and remediation workflow.
  - AC: Pen test scheduled; findings tracked to remediation with SLAs.

## Platform Security - Operational
- [x] SEC-014 Implement least-privilege access policies (RBAC).
  - AC: Roles defined, access audited, and least-privilege verified.
  - Spec draft (SEC-014..SEC-019): scope_tasks/specs/security/SEC-014_019_operational_security_spec.md
- [x] SEC-015 Implement just-in-time access workflow.
  - AC: JIT access approved, time-bound, and fully logged.
- [x] SEC-016 Implement privileged access management controls.
  - AC: Privileged sessions recorded with break-glass tests.
- [x] SEC-017 Implement security training tracking for staff.
  - AC: Training completion tracked with compliance reports.
- [x] SEC-018 Implement incident response plan and runbook.
  - AC: Runbook approved and at least one tabletop exercise completed.
- [x] SEC-019 Implement bug bounty program platform integration.
  - AC: Program live with intake, triage, and response SLAs.

## Wallet Security
- [x] SEC-020 Implement HSM-backed key management for hot wallets.
  - AC: Keys stored in HSM with signing tests and access logs.
  - Spec draft (SEC-020..SEC-025): scope_tasks/specs/security/SEC-020_025_wallet_security_spec.md
- [x] SEC-021 Implement MPC signing for supported assets.
  - AC: MPC signing tested for supported assets with key-share controls.
- [x] SEC-022 Implement geographic key distribution controls.
  - AC: Key shares distributed with quorum tests and audit logs.
- [x] SEC-023 Implement air-gapped cold storage procedures.
  - AC: Procedures documented with at least one drill run.
- [x] SEC-024 Implement key rotation schedule and automation.
  - AC: Rotation executed in staging with audit trail and rollback plan.
- [x] SEC-025 Implement disaster recovery procedures for keys.
  - AC: Key recovery tested with documented outcomes.

## Transaction Security
- [x] SEC-026 Implement multi-signature approval thresholds.
  - AC: Thresholds enforced with approval tests and audit logs.
  - Spec draft (SEC-026..SEC-030): scope_tasks/specs/security/SEC-026_030_transaction_security_spec.md
- [x] SEC-027 Implement tiered approval workflows by amount.
  - AC: Approval tiers configurable; dual approval enforced and logged.
- [x] SEC-028 Implement time-locked transaction release.
  - AC: Time-lock enforced with override approvals and logs.
- [x] SEC-029 Implement withdrawal velocity limits.
  - AC: Velocity limits enforced with alerts and tuning controls.
- [x] SEC-030 Implement manual review triggers for anomalous withdrawals.
  - AC: Triggers route to queue with SLAs and audit logs.

## User Security
- [x] SEC-031 Implement strong password policies and validators.
  - AC: Policies enforced with negative tests and audit logs.
  - Spec draft (SEC-031..SEC-035): scope_tasks/specs/security/SEC-031_035_user_security_spec.md
- [x] SEC-032 Implement breached password detection.
  - AC: Policies enforced with negative tests and audit logs.
- [x] SEC-033 Implement account lockout policies for failed attempts.
  - AC: Lockouts enforced with alerts on brute force attempts.
- [x] SEC-034 Implement suspicious login detection.
  - AC: Detection rules alert users and security ops with logs.
- [x] SEC-035 Implement device management UI and API.
  - AC: Devices list, revoke, and audit history validated.

## Anti-Fraud
- [x] SEC-036 Implement fraud scoring service integration.
  - AC: Scoring integrated with thresholds, fallback handling, and monitoring.
  - Spec draft (SEC-036..SEC-040): scope_tasks/specs/security/SEC-036_040_anti_fraud_spec.md
- [x] SEC-037 Implement behavioral analytics for fraud detection.
  - AC: Models scored with monitoring and alerting on anomalies.
- [x] SEC-038 Implement device fingerprinting service.
  - AC: Fingerprints captured with privacy controls and accuracy tests.
- [x] SEC-039 Implement IP reputation checks.
  - AC: Reputation checks enforced with override audits.
- [x] SEC-040 Implement velocity checks across deposits and withdrawals.
  - AC: Velocity rules applied across flows with alerts and tuning.
