# MARG-014 to MARG-017 Liquidation Features Specification

Status: Draft

## Purpose
Define partial liquidation thresholds, liquidation price endpoints, and reporting.

## Goals
- Provide transparency to users.
- Maintain audit logs for liquidation events.

## Partial Liquidation (MARG-014)
- Trigger partial liquidation at defined thresholds.
- Reduce position size to restore margin.

## Liquidation Price Calculator (MARG-015)
- Expose endpoint for estimated liquidation price.
- Use mark price and current margin parameters.

## Liquidation History (MARG-016)
- Record liquidation events with details and outcomes.

## Insurance Fund Reporting (MARG-017)
- Publish fund balance and recent usage.

## Failure Modes
- Data lag: mark estimates as stale and warn.

## Test Plan
- Endpoint calculation tests.
- History and reporting validation.
