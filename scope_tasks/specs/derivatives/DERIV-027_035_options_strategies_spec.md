# DERIV-027 to DERIV-035 Options Strategies Specification

Status: Draft

## Purpose
Define supported options strategies and validation rules.

## Goals
- Validate multi-leg strategies and margin impact.
- Support common strategies and custom baskets.

## Non-Goals
- Advanced exotic strategies.

## Strategy Support
- Covered call (DERIV-027)
- Protective put (DERIV-028)
- Vertical spread (DERIV-029)
- Horizontal spread (DERIV-030)
- Diagonal spread (DERIV-031)
- Straddle (DERIV-032)
- Strangle (DERIV-033)
- Iron condor (DERIV-034)
- Custom multi-leg (DERIV-035)

## Validation
- Verify leg compatibility and expiration rules.
- Validate net risk and margin requirements.

## Failure Modes
- Invalid strategy combos rejected with reason.

## Test Plan
- Strategy validation tests with edge cases.
