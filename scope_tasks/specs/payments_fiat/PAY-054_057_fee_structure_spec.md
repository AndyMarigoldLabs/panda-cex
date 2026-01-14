# PAY-054 to PAY-057 Fee Structure Specification

Status: Draft

## Purpose
Define fee calculations for deposits, withdrawals, conversion, and express processing.

## Goals
- Accurate fees with predictable rounding.
- Versioned fee schedules for auditability.

## Deposit Fees (PAY-054)
- Percentage or fixed fees per method.
- Apply caps and minimums.

## Withdrawal Fees (PAY-055)
- Fixed platform fee plus network fee where applicable.

## Conversion Fees (PAY-056)
- Apply basis point fee on FX conversion.

## Express Processing (PAY-057)
- Optional premium fee for expedited rails.

## Failure Modes
- Fee schedule missing: fail closed and alert.

## Test Plan
- Rounding and precision tests.
- Schedule versioning and rollback tests.
