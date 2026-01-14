# API-023 to API-029 gRPC API Specification

Status: Draft

## Purpose
Define protobuf schemas, gRPC gateway, and service coverage.

## Goals
- Strongly typed API with streaming support.
- Compatibility checks via code generation.

## Non-Goals
- Full service implementation.

## Protobuf Schemas (API-023)
- Trading, market data, account, wallet.

## Gateway (API-024)
- Bidirectional streaming with auth and backpressure.
- Order entry routes through per-pair sequencer; ring saturation triggers backpressure or rejects.

## Services (API-025 to API-028)
- Trading, market data, account, wallet.

## Code Generation (API-029)
- CI pipelines for client generation.

## Failure Modes
- Schema mismatch: fail build and alert.

## Test Plan
- Protobuf compatibility tests.
- Streaming auth tests.
