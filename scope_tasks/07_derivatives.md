# Derivatives

## Perpetual Futures
- [x] DERIV-001 Implement linear (USDT-margined) perpetual contract specs.
  - AC: Implemented with tests and validation.
  - Spec draft (DERIV-001..DERIV-011): scope_tasks/specs/derivatives/DERIV-001_011_perpetuals_spec.md
- [x] DERIV-002 Implement inverse (coin-margined) perpetual contract specs.
  - AC: Implemented with tests and validation.
- [x] DERIV-003 Implement quanto perpetual contract specs.
  - AC: Implemented with tests and validation.
- [x] DERIV-004 Implement funding interval scheduler (8-hour cadence).
  - AC: Implemented with tests and validation.
- [x] DERIV-005 Implement interest rate component for funding.
  - AC: Implemented with tests and validation.
- [x] DERIV-006 Implement premium/discount component for funding.
  - AC: Implemented with tests and validation.
- [x] DERIV-007 Implement funding rate caps and floor rules.
  - AC: Implemented with tests and validation.
- [x] DERIV-008 Implement real-time funding countdown feed.
  - AC: Implemented with tests and validation.
- [x] DERIV-009 Implement index price aggregation for mark price.
  - AC: Implemented with tests and validation.
- [x] DERIV-010 Implement mark price smoothing (moving average).
  - AC: Implemented with tests and validation.
- [x] DERIV-011 Implement manipulation resistance checks for mark price.
  - AC: Implemented with tests and validation.

## Dated Futures
- [x] DERIV-012 Implement weekly expiry futures.
  - AC: Implemented with tests and validation.
  - Spec draft (DERIV-012..DERIV-018): scope_tasks/specs/derivatives/DERIV-012_018_dated_futures_spec.md
- [x] DERIV-013 Implement bi-weekly expiry futures.
  - AC: Implemented with tests and validation.
- [x] DERIV-014 Implement monthly expiry futures.
  - AC: Implemented with tests and validation.
- [x] DERIV-015 Implement quarterly expiry futures.
  - AC: Implemented with tests and validation.
- [x] DERIV-016 Implement cash settlement at index price.
  - AC: Implemented with tests and validation.
- [x] DERIV-017 Implement physical delivery option (if enabled).
  - AC: Implemented with tests and validation.
- [x] DERIV-018 Implement auto-rollover capability for expiring contracts.
  - AC: Implemented with tests and validation.

## Options
- [x] DERIV-019 Implement European options lifecycle (listing, trading, expiry).
  - AC: Implemented with tests and validation.
  - Spec draft (DERIV-019..DERIV-026): scope_tasks/specs/derivatives/DERIV-019_026_options_spec.md
- [x] DERIV-020 Implement American options framework (future toggle).
  - AC: Implemented with tests and validation.
- [x] DERIV-021 Implement vanilla call/put contract specs.
  - AC: Implemented with tests and validation.
- [x] DERIV-022 Implement options chain view data service.
  - AC: Implemented with tests and validation.
- [x] DERIV-023 Implement Greeks calculation service (delta, gamma, theta, vega, rho).
  - AC: Implemented with tests and validation.
- [x] DERIV-024 Implement implied volatility surface calculation.
  - AC: Implemented with tests and validation.
- [x] DERIV-025 Implement options strategy builder (multi-leg).
  - AC: Implemented with tests and validation.
- [x] DERIV-026 Implement auto-exercise at expiry.
  - AC: Implemented with tests and validation.

## Options Strategies
- [x] DERIV-027 Implement covered call strategy support.
  - AC: Implemented with tests and validation.
  - Spec draft (DERIV-027..DERIV-035): scope_tasks/specs/derivatives/DERIV-027_035_options_strategies_spec.md
- [x] DERIV-028 Implement protective put strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-029 Implement vertical spread strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-030 Implement horizontal spread strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-031 Implement diagonal spread strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-032 Implement straddle strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-033 Implement strangle strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-034 Implement iron condor strategy support.
  - AC: Implemented with tests and validation.
- [x] DERIV-035 Implement custom multi-leg strategy support.
  - AC: Implemented with tests and validation.

## Derivatives Risk Management
- [x] DERIV-036 Implement per-account position limits.
  - AC: Implemented with tests and validation.
  - Spec draft (DERIV-036..DERIV-042): scope_tasks/specs/derivatives/DERIV-036_042_risk_management_spec.md
- [x] DERIV-037 Implement open interest limits.
  - AC: Implemented with tests and validation.
- [x] DERIV-038 Implement concentration limits.
  - AC: Implemented with tests and validation.
- [x] DERIV-039 Implement price band circuit breakers.
  - AC: Implemented with tests and validation.
- [x] DERIV-040 Implement trading halt triggers.
  - AC: Implemented with tests and validation.
- [x] DERIV-041 Implement reduce-only trading mode.
  - AC: Implemented with tests and validation.
- [x] DERIV-042 Implement market-wide circuit breaker controls.
  - AC: Implemented with tests and validation.
