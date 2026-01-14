# SEC-020 to SEC-025 Wallet Security Specification

Status: Draft

## Purpose
Define wallet key management and custody security procedures.

## Goals
- Strong key protection for hot and cold storage.
- Tested recovery procedures.

## Non-Goals
- Detailed key ceremony operations.

## Controls
- HSM-backed key management (SEC-020).
- MPC signing for supported assets (SEC-021).
- Geographic key distribution (SEC-022).
- Air-gapped cold storage procedures (SEC-023).
- Key rotation schedule and automation (SEC-024).
- Disaster recovery for keys (SEC-025).

## Failure Modes
- Key compromise: emergency freeze and rotation.

## Test Plan
- Signing tests and access logs.
- Recovery drill validation.
