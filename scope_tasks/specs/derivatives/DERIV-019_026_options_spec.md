# DERIV-019 to DERIV-026 Options Specification

Status: Draft

## Purpose
Define options lifecycle, contracts, greeks, volatility surface, strategies, and auto-exercise.

## Goals
- European options support with extendable framework.
- Accurate greeks and IV calculations.
- Automated exercise at expiry.

## Non-Goals
- OTC options trading.

## Options Lifecycle
- European options listing, trading, and expiry (DERIV-019).
- American options framework toggle (DERIV-020).

## Contract Specs
- Vanilla call and put (DERIV-021).
- Options chain view data service (DERIV-022).

## Analytics
- Greeks calculation (DERIV-023): delta, gamma, theta, vega, rho.
- Implied volatility surface (DERIV-024).

## Strategies
- Strategy builder (DERIV-025) with multi-leg support.

## Auto-Exercise
- Auto-exercise at expiry (DERIV-026) for in-the-money options.

## Failure Modes
- Volatility surface unavailable: fallback to prior surface.

## Test Plan
- Greeks accuracy tests.
- Chain view data integrity.
- Auto-exercise scenarios.
