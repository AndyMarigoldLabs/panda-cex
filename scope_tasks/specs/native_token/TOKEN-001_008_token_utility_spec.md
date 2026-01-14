# TOKEN-001 to TOKEN-008 Token Utility Specification

Status: Draft

## Purpose
Define PANDA token utility features including fee discounts, tiering, governance, and access gating.

## Goals
- Consistent utility benefits with auditability.
- Clear eligibility thresholds and enforcement.

## Non-Goals
- Token issuance or on-chain governance contracts.

## Fee and Withdrawal Benefits
- Fee payment with PANDA and discount application (TOKEN-001).
- Reduced withdrawal fees for PANDA holders (TOKEN-002).

## Staking and VIP Benefits
- Higher staking APY tiers for PANDA holders (TOKEN-003).
- VIP tier qualification via PANDA balance (TOKEN-004).

## Access Gating
- Exclusive feature access gating (TOKEN-005).
- IEO participation gating via PANDA holdings (TOKEN-007).
- NFT marketplace access gating (TOKEN-008).

## Governance
- Governance voting module for PANDA holders (TOKEN-006).

## Failure Modes
- Balance feed unavailable: use cached balance and flag stale.

## Test Plan
- Eligibility and discount calculation tests.
- Governance voting eligibility tests.
