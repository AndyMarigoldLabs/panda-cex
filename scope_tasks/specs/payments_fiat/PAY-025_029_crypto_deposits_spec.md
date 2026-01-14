# PAY-025 to PAY-029 Crypto Deposit Specification

Status: Draft

## Purpose
Define on-chain deposit detection, address generation, confirmation rules, memo handling, and token transfers.

## Goals
- Reliable on-chain crediting with reorg safety.
- Proper memo or tag handling for tagged chains.

## Non-Goals
- Custody wallet key management design.

## On-Chain Detection (PAY-025)
- Index chain data and detect inbound transfers.
- Wait for confirmation threshold per asset and amount.

## HD Address Generation (PAY-026)
- Generate per-user deposit addresses with derivation paths.
- Track address usage and rotation rules.

## Confirmation Rules (PAY-027)
- Dynamic thresholds based on asset risk and amount size.

## Memo or Tag Handling (PAY-028)
- Require memo for assets like XRP or XLM.
- Mis-tagged deposits routed to manual recovery.

## Smart Contract Tokens (PAY-029)
- Detect token transfers and validate contract allowlist.

## Failure Modes
- Chain reorg: roll back pending credits and reprocess.
- Unsupported token: reject and notify user.

## Test Plan
- Reorg simulation and confirmation threshold tests.
- Memo missing or incorrect cases.
- Token deposit detection with allowlist.
