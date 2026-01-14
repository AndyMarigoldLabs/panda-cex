# WAL-017 to WAL-023 Supported Assets Specification

Status: Draft

## Purpose
Define asset registry, metadata, and support criteria for crypto, fiat, and tokenized assets.

## Goals
- Central registry of supported assets and networks.
- Consistent metadata and risk attributes.
- Clear criteria for enabling asset classes.

## Non-Goals
- Listing policy or review workflow (handled in lifecycle spec).

## Asset Registry (WAL-017)
- Asset schema includes symbol, name, chain, decimals, contract, and status.
- Versioned registry with change audit.

## Major Cryptocurrencies (WAL-018)
- Support BTC, ETH, and top market cap assets.
- Require testnet validation for deposits and withdrawals.

## Stablecoins (WAL-019)
- Support major stablecoins per chain with issuer risk review.

## DeFi and L2 Tokens (WAL-020)
- Support tokens with adequate liquidity and technical support.

## NFT Custody (WAL-021)
- Custody only, no trading initially.
- Support ERC-721 and ERC-1155 metadata tracking.

## Fiat Wallets (WAL-022)
- Support core fiat currencies with payment partners.

## Tokenized Metals (WAL-023)
- Support regulated asset-backed tokens with custody verification.

## Failure Modes
- Unsupported asset deposit: quarantine and notify.
- Contract upgrade: pause deposits and revalidate.

## Test Plan
- Registry validation tests.
- Testnet deposit and withdrawal for each class.
