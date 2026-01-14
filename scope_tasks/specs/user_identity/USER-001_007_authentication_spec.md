# USER-001 to USER-007 Authentication Specification

Status: Draft

## Purpose
Define authentication flows for email or password, phone verification, OAuth providers, passkeys, and hardware security keys.

## Goals
- Secure account creation and login with audit logging.
- Strong password hashing and rate limiting.
- OAuth logins with proper token validation and account linking.
- WebAuthn support for passkeys and hardware security keys.

## Non-Goals
- UI design for login screens.
- Full device trust scoring (handled in session management).

## Email and Password (USER-001)
- Password hashing uses Argon2id (preferred) or bcrypt with per-user salt and global pepper.
- Enforce password policy: minimum length, complexity, and breach checks.
- Login uses constant-time comparison and uniform error responses.
- Rate limit by account, IP, and device fingerprint.
- Password reset requires time-bound token and recent MFA.

## Phone Verification (USER-002)
- Phone numbers stored in E.164 format.
- OTP delivery via provider; OTP expires within a short window.
- Enforce resend cooldown and max attempts per window.
- Verification events are logged with provider response metadata.

## OAuth Login (USER-003 to USER-005)
- Providers: Google, Apple, Twitter or X.
- Use OAuth 2.0 with PKCE, state, and nonce protection.
- Validate issuer, audience, and signature on ID tokens.
- Support account linking for existing emails with verified ownership.
- Store provider subject and refresh tokens encrypted at rest.

## Passkeys and WebAuthn (USER-006)
- Support WebAuthn registration and authentication ceremonies.
- Allow platform authenticators and synced passkeys.
- Verify challenge, origin, rpId, and signature for each assertion.

## Hardware Security Keys (USER-007)
- Support cross-platform WebAuthn authenticators (FIDO2 keys).
- Allow multiple keys per account with labels and last used timestamps.
- Provide recovery flow with secondary factors.

## Audit and Logging
- Log all auth events: signup, login, failure, logout, reset, token refresh.
- Include correlation id, ip, device id, and risk score.

## Failure Modes
- Provider outage: OAuth login disabled with clear error.
- OTP delivery failures: fallback to email or support flow.
- WebAuthn unsupported: allow alternate MFA.

## Test Plan
- Successful and failed login for each auth method.
- Rate limit and lockout tests.
- OAuth token validation and replay protection tests.
- WebAuthn registration and assertion tests.
