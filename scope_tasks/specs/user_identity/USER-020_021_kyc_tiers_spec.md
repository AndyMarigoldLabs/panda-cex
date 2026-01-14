# USER-020 to USER-021 KYC and AML Tiering Specification

Status: Draft

## Purpose
Define tier model, eligibility rules, and withdrawal limits for tiers 0 to 4.

## Goals
- Enforce trading and withdrawal limits by tier.
- Clear upgrade and downgrade rules with audit trails.

## Non-Goals
- Vendor selection for verification.

## Tier Model (USER-020)
- Tier 0: email only, view-only.
- Tier 1: basic info and phone verification.
- Tier 2: identity document and selfie.
- Tier 3: proof of address and source of funds.
- Tier 4: institutional verification and UBO checks.
- Tier transitions require successful verification and review where needed.

## Withdrawal Limits (USER-021)
- Limits configured per tier and jurisdiction.
- Daily limits based on rolling 24h window.
- Overrides require compliance approval with audit log.

## Failure Modes
- Verification expiry triggers downgrade until re-verified.
- Conflicting tier rules resolved by most restrictive policy.

## Test Plan
- Tier upgrade and downgrade scenarios.
- Withdrawal enforcement for each tier.
- Admin override audit log verification.
