# Margin Trading

## Margin Modes
- [x] MARG-001 Implement cross margin wallet and shared margin calculations.
  - AC: Implemented with tests and validation.
  - Spec draft (MARG-001..MARG-005): scope_tasks/specs/margin_trading/MARG-001_005_margin_modes_spec.md
- [x] MARG-002 Implement automatic margin transfers for cross margin.
  - AC: Implemented with tests and validation.
- [x] MARG-003 Implement portfolio-level liquidation logic for cross margin.
  - AC: Implemented with tests and validation.
- [x] MARG-004 Implement isolated margin wallet and per-position allocations.
  - AC: Implemented with tests and validation.
- [x] MARG-005 Implement position-level liquidation logic for isolated margin.
  - AC: Implemented with tests and validation.

## Margin Parameters
- [x] MARG-006 Implement IMR and MMR parameter storage and enforcement.
  - AC: Implemented with tests and validation.
  - Spec draft (MARG-006..MARG-008): scope_tasks/specs/margin_trading/MARG-006_008_margin_parameters_spec.md
- [x] MARG-007 Implement leverage tier rules by position size.
  - AC: Implemented with tests and validation.
- [x] MARG-008 Implement auto-deleveraging (ADL) ranking calculation.
  - AC: Implemented with tests and validation.

## Liquidation Engine
- [x] MARG-009 Implement margin call warning notifications (email/push/SMS).
  - AC: Implemented with tests and validation.
  - Spec draft (MARG-009..MARG-013): scope_tasks/specs/margin_trading/MARG-009_013_liquidation_engine_spec.md
- [x] MARG-010 Implement liquidation attempt via limit order reduction.
  - AC: Implemented with tests and validation.
- [x] MARG-011 Implement forced liquidation at bankruptcy price.
  - AC: Implemented with tests and validation.
- [x] MARG-012 Implement insurance fund coverage for liquidation shortfall.
  - AC: Implemented with tests and validation.
- [x] MARG-013 Implement ADL execution when insurance fund is depleted.
  - AC: Implemented with tests and validation.

## Liquidation Features
- [x] MARG-014 Implement partial liquidation logic and thresholds.
  - AC: Implemented with tests and validation.
  - Spec draft (MARG-014..MARG-017): scope_tasks/specs/margin_trading/MARG-014_017_liquidation_features_spec.md
- [x] MARG-015 Implement liquidation price calculator endpoints.
  - AC: Implemented with tests and validation.
- [x] MARG-016 Implement liquidation history reporting.
  - AC: Implemented with tests and validation.
- [x] MARG-017 Implement insurance fund status reporting.
  - AC: Implemented with tests and validation.
