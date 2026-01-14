# SEC-031 to SEC-035 User Security Specification

Status: Draft

## Purpose
Define user account security controls and device management.

## Goals
- Strong authentication controls and detection of abuse.

## Non-Goals
- UI design for security settings.

## Controls
- Strong password policies (SEC-031).
- Breached password detection (SEC-032).
- Account lockout policies (SEC-033).
- Suspicious login detection (SEC-034).
- Device management UI and API (SEC-035).

## Failure Modes
- High risk login: require step-up verification.

## Test Plan
- Lockout and detection tests.
- Device revoke workflow tests.
