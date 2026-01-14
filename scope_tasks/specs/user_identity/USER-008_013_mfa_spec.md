# USER-008 to USER-013 Multi-Factor Authentication Specification

Status: Draft

## Purpose
Define MFA enrollment, challenge, and recovery flows for TOTP, SMS, email, hardware keys, biometrics, and push approvals.

## Goals
- Multiple MFA options with clear priority and fallback.
- Secure recovery with audit trails and delays.
- High availability for MFA services.

## Non-Goals
- Mobile app UI design.
- Custom hardware token support beyond FIDO2.

## TOTP (USER-008)
- RFC 6238 compliant with configurable time step.
- Display secret once and store encrypted at rest.
- Require reauthentication to enroll or disable.
- Provide recovery codes with one-time usage.

## SMS OTP (USER-009)
- Short-lived codes with resend cooldown.
- Delivery monitoring and explicit warning about SMS risk.
- Rate limit by account, IP, and phone number.

## Email OTP (USER-010)
- Time-bound OTP sent to verified email.
- Rate limit and lockout after repeated failures.

## Hardware Key MFA (USER-011)
- Use WebAuthn assertion as second factor.
- Enforce user verification or presence depending on key.

## Biometric Hooks (USER-012)
- Use device platform APIs for biometric verification.
- Store only assertion results, no biometric data.

## Push Approvals (USER-013)
- Device registration with signed device key.
- Push challenge includes nonce and expires quickly.
- Require explicit approve or deny within time window.

## Recovery and Fallback
- Recovery codes usable only once.
- Support verified customer support recovery with cooling period.
- Disallow disabling MFA without a verified alternate factor.

## Failure Modes
- SMS delivery failure triggers fallback to email or TOTP.
- Push token invalidation requires re-enrollment.

## Test Plan
- Enrollment and challenge flows for each MFA type.
- Recovery code generation and consumption.
- Rate limit enforcement and audit logging.
