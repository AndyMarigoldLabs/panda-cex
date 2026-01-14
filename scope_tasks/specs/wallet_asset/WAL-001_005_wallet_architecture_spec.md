# WAL-001 to WAL-005 Wallet Architecture Specification

Status: Draft

## Purpose
Define wallet tiering, access policies, and operational controls for hot, warm, cold, and vault storage.

## Goals
- Clear separation of wallet tiers with strict access boundaries.
- Operational safety for large balance storage.
- Auditability for all access and movement between tiers.

## Non-Goals
- Specific custody vendor selection.
- Detailed HSM or MPC implementation (covered in security spec).

## Wallet Tiers
### Hot Wallet (WAL-002)
- Online signing for automated withdrawals and hot rebalancing.
- Low balance limits with frequent sweeps to warm or cold.
- Access via restricted service accounts and rate limited APIs.

### Warm Wallet (WAL-003)
- Semi-online signing with approval workflow.
- Used for periodic top-ups of hot wallets.
- Requires multi-approver policy and time-based delays.

### Cold Wallet (WAL-004)
- Offline signing environment with strict physical controls.
- Used for long-term custody and large transfers.
- Access requires in-person or multi-party protocol.

### Vault (WAL-005)
- Time-locked controls and dual approval for movement.
- Used for highest value reserves and regulated custody rules.

## Access Policies (WAL-001)
- Role-based access with least privilege.
- Segregation of duties for request, approval, and execution.
- Full audit logging for every access or signing request.

## Failure Modes
- Unauthorized access attempt: deny and alert.
- Tier policy violation: block transfer and require approval.
- Key compromise: trigger emergency freeze and key rotation.

## Test Plan
- Access control tests by role and tier.
- Simulated transfer flows between tiers.
- Audit log completeness checks.
