# User Management and Identity

## Authentication
- [x] USER-001 Implement email/password auth with bcrypt/argon2 hashing and policy checks.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.
  - Spec draft (USER-001..USER-007): scope_tasks/specs/user_identity/USER-001_007_authentication_spec.md
- [x] USER-002 Implement phone number verification flow with OTP.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.
- [x] USER-003 Implement OAuth login for Google.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.
- [x] USER-004 Implement OAuth login for Apple.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.
- [x] USER-005 Implement OAuth login for Twitter/X.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.
- [x] USER-006 Implement passkey/WebAuthn registration and login.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.
- [x] USER-007 Implement hardware security key (YubiKey/FIDO2) support.
  - AC: Auth flows tested for success/failure, rate limits enforced, and audit logs captured.

## Multi-Factor Authentication
- [x] USER-008 Implement TOTP enrollment, verification, and recovery flows.
  - AC: MFA enrollment/challenge/recovery tested; backup paths and audit logs verified.
  - Spec draft (USER-008..USER-013): scope_tasks/specs/user_identity/USER-008_013_mfa_spec.md
- [x] USER-009 Implement SMS OTP MFA with delivery monitoring and fallback warnings.
  - AC: MFA enrollment/challenge/recovery tested; backup paths and audit logs verified.
- [x] USER-010 Implement email OTP MFA.
  - AC: MFA enrollment/challenge/recovery tested; backup paths and audit logs verified.
- [x] USER-011 Implement hardware security key MFA challenges.
  - AC: MFA enrollment/challenge/recovery tested; backup paths and audit logs verified.
- [x] USER-012 Implement biometric MFA hooks for supported devices.
  - AC: MFA enrollment/challenge/recovery tested; backup paths and audit logs verified.
- [x] USER-013 Implement push notification MFA approvals.
  - AC: MFA enrollment/challenge/recovery tested; backup paths and audit logs verified.

## Session Management
- [x] USER-014 Implement JWT access tokens with short expiry and refresh token rotation.
  - AC: Token lifecycle tested (issue/refresh/revoke); anomaly alerts and session logs verified.
  - Spec draft (USER-014..USER-019): scope_tasks/specs/user_identity/USER-014_019_session_management_spec.md
- [x] USER-015 Implement device fingerprinting and device registry.
  - AC: Token lifecycle tested (issue/refresh/revoke); anomaly alerts and session logs verified.
- [x] USER-016 Implement concurrent session limits and eviction policy.
  - AC: Token lifecycle tested (issue/refresh/revoke); anomaly alerts and session logs verified.
- [x] USER-017 Implement geographic anomaly detection on login sessions.
  - AC: Token lifecycle tested (issue/refresh/revoke); anomaly alerts and session logs verified.
- [x] USER-018 Implement session activity logging and audit trail.
  - AC: Token lifecycle tested (issue/refresh/revoke); anomaly alerts and session logs verified.
- [x] USER-019 Implement remote session termination.
  - AC: Token lifecycle tested (issue/refresh/revoke); anomaly alerts and session logs verified.

## KYC/AML Verification - Tiers
- [x] USER-020 Implement tier model and eligibility rules for Tiers 0-4.
  - AC: Tier rules enforced across trading/withdrawals with negative tests and audit logs.
  - Spec draft (USER-020..USER-021): scope_tasks/specs/user_identity/USER-020_021_kyc_tiers_spec.md
- [x] USER-021 Implement withdrawal limits per tier and enforcement.
  - AC: Tier rules enforced across trading/withdrawals with negative tests and audit logs.

## KYC/AML Verification - Components
- [x] USER-022 Implement document capture, OCR, and validation pipeline.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
  - Spec draft (USER-022..USER-029): scope_tasks/specs/user_identity/USER-022_029_kyc_components_spec.md
- [x] USER-023 Implement liveness detection flow.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
- [x] USER-024 Implement face matching between selfie and ID.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
- [x] USER-025 Implement address verification workflow.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
- [x] USER-026 Implement PEP screening integration.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
- [x] USER-027 Implement sanctions list screening (OFAC, UN, EU).
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
- [x] USER-028 Implement adverse media screening.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.
- [x] USER-029 Implement ongoing monitoring and re-screening cadence.
  - AC: Verification steps validated with sample docs and failure cases; evidence retained.

## KYC/AML Verification - Third-Party Integrations
- [x] USER-030 Implement Jumio integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
  - Spec draft (USER-030..USER-040): scope_tasks/specs/user_identity/USER-030_040_kyc_vendor_integrations_spec.md
- [x] USER-031 Implement Onfido integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-032 Implement Sumsub integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-033 Implement Veriff integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-034 Implement Chainalysis integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-035 Implement Elliptic integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-036 Implement TRM Labs integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-037 Implement ComplyAdvantage integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-038 Implement Refinitiv integration (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-039 Implement Plaid integration for bank verification (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.
- [x] USER-040 Implement Yodlee integration for bank verification (if selected).
  - AC: Vendor sandbox integration tested; error handling and PII safeguards verified.

## Account Management
- [x] USER-041 Implement account type model (individual, joint, corporate, institutional).
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
  - Spec draft (USER-041..USER-050): scope_tasks/specs/user_identity/USER-041_050_account_management_spec.md
- [x] USER-042 Implement sub-account support for institutional accounts.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-043 Implement managed accounts with delegated permissions.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-044 Implement multi-fiat currency support per account.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-045 Implement multi-wallet per asset per account.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-046 Implement API key management with granular permissions.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-047 Implement IP whitelisting for API keys and login.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-048 Implement withdrawal address whitelisting.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-049 Implement account activity logs and admin review tools.
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.
- [x] USER-050 Implement account data export (CSV, PDF).
  - AC: Permissions enforced, audit logs captured, and export/whitelist workflows verified.

## Access Control and Entitlements
- [x] USER-051 Define entitlement model and policy schema (resource/action).
  - AC: Entitlement schema documented with ownership and review signoff.
  - Spec draft (USER-051..USER-056): scope_tasks/specs/user_identity/USER-051_056_access_control_spec.md
- [x] USER-052 Implement policy decision service (PDP) with audit logging.
  - AC: PDP returns decisions with structured audit logs.
- [x] USER-053 Implement policy admin tools and override approvals.
  - AC: Overrides require approvals and are fully audited.
- [x] USER-054 Implement policy distribution, caching, and refresh strategies.
  - AC: Cache TTL/invalidation defined with metrics for hit/miss.
- [x] USER-055 Implement entitlement checks in gateways/services with error contracts.
  - AC: Denied requests return standard errors and reasons.
- [x] USER-056 Implement user-facing feature availability handling and downgrade flows.
  - AC: UI shows availability and downgrade flows are tested.
