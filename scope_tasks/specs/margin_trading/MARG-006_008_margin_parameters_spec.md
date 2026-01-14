# MARG-006 to MARG-008 Margin Parameters Specification

Status: Draft

## Purpose
Define IMR/MMR parameters, leverage tiers, and ADL ranking.

## Goals
- Parameterized margin rules per instrument.
- Transparent leverage tiers by position size.
- Deterministic ADL ranking.

## Non-Goals
- Risk engine calibration.

## IMR and MMR (MARG-006)
- Store IMR and MMR per instrument and tier.
- Validate at order entry and on mark price updates.

## Leverage Tiers (MARG-007)
- Max leverage decreases with larger position size.
- Enforce tiers on position increases.

## ADL Ranking (MARG-008)
- Rank positions by leverage and profit for ADL.
- Publish rank data to clients.

## Failure Modes
- Missing params: fail closed and alert.
- Tier mismatch: reject order and log.

## Test Plan
- Parameter enforcement tests.
- Leverage tier boundary cases.
- ADL ranking consistency tests.
