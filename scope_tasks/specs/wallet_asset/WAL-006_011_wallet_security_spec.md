# WAL-006 to WAL-011 Wallet Security Measures Specification

Status: Draft

## Purpose
Define security controls for wallet key management, signing policies, and recovery.

## Goals
- Strong protection of keys across tiers.
- Controlled signing via multi-signature or MPC.
- Safe recovery with documented procedures.

## Non-Goals
- Vendor selection for HSM or MPC.
- Detailed key ceremony documentation.

## Multi-Signature Policies (WAL-006)
- Define m-of-n per asset and tier.
- Higher thresholds for larger amounts and colder tiers.

## HSM Integration (WAL-007)
- Hot wallet keys stored in HSM with strict access policies.
- Signing requests require authenticated service identity and policy checks.

## TSS or MPC Signing (WAL-008)
- Use distributed key shares for supported chains.
- Quorum rules aligned with tier policy.

## Geographic Key Distribution (WAL-009)
- Key shares split across regions and operators.
- Prevent single-region compromise from signing.

## Key Rotation (WAL-010)
- Scheduled rotation with migration windows.
- Rotation events recorded and verified.

## Shamir Secret Sharing (WAL-011)
- Split recovery secrets across custodians.
- Use sealed envelopes and recovery drills.

## Failure Modes
- Key share loss: invoke recovery workflow.
- HSM failure: failover to standby with dual approval.
- MPC quorum unavailable: defer signing and alert.

## Test Plan
- Multi-sig threshold enforcement tests.
- Key rotation drills and validation.
- Recovery drill simulations with audit logs.
