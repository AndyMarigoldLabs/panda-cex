# SDK and API Architecture

## REST API
- [x] API-001 Define REST API standards and resource naming.
  - AC: Spec versioned, reviewed for security/compliance, and test plan approved.
  - Spec draft (API-001..API-009): scope_tasks/specs/api_sdk/API-001_009_rest_api_spec.md
- [x] API-002 Implement JSON request/response schemas and validation.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-003 Implement tiered rate limiting for REST.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-004 Implement HMAC-SHA256 request signing.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-005 Implement timestamp validation and replay protection.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-006 Implement IP whitelisting for REST API keys.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-007 Implement public endpoints for market data and system status.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-008 Implement private endpoints for account, trading, wallet.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.
- [x] API-009 Implement authenticated order management endpoints.
  - AC: Auth/signing, rate limits, and schema validation tested; error contracts verified.

## WebSocket API
- [x] API-010 Implement WebSocket gateway with real-time streaming.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
  - Spec draft (API-010..API-022): scope_tasks/specs/api_sdk/API-010_022_websocket_api_spec.md
- [x] API-011 Implement MessagePack binary protocol support.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-012 Implement JSON protocol support.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-013 Implement per-message deflate compression.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-014 Implement auto-reconnect guidance and sequence recovery.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-015 Implement subscription management and fan-out.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-016 Implement heartbeat/ping-pong and connection liveness.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-017 Implement order book update channel.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-018 Implement trade stream channel.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-019 Implement ticker updates channel.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-020 Implement user order updates channel.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-021 Implement position updates channel.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.
- [x] API-022 Implement account balance updates channel.
  - AC: Sequence recovery and reconnect tested; latency/throughput targets verified.

## gRPC API
- [x] API-023 Define protobuf schemas for trading, market data, account, wallet.
  - AC: Spec versioned, reviewed for security/compliance, and test plan approved.
  - Spec draft (API-023..API-029): scope_tasks/specs/api_sdk/API-023_029_grpc_api_spec.md
- [x] API-024 Implement gRPC gateway with bidirectional streaming.
  - AC: Protobuf compatibility tests pass; streaming auth and backpressure tested.
- [x] API-025 Implement gRPC service for trading.
  - AC: Protobuf compatibility tests pass; streaming auth and backpressure tested.
- [x] API-026 Implement gRPC service for market data.
  - AC: Protobuf compatibility tests pass; streaming auth and backpressure tested.
- [x] API-027 Implement gRPC service for account.
  - AC: Protobuf compatibility tests pass; streaming auth and backpressure tested.
- [x] API-028 Implement gRPC service for wallet.
  - AC: Protobuf compatibility tests pass; streaming auth and backpressure tested.
- [x] API-029 Implement client code generation pipelines.
  - AC: Protobuf compatibility tests pass; streaming auth and backpressure tested.

## WebRTC
- [x] API-030 Implement WebRTC peer connection service for low latency feeds.
  - AC: Latency targets validated; entitlement gating and fallback tested.
  - Spec draft (API-030..API-034): scope_tasks/specs/api_sdk/API-030_034_webrtc_api_spec.md
- [x] API-031 Implement binary protocol for WebRTC streams.
  - AC: Latency targets validated; entitlement gating and fallback tested.
- [x] API-032 Implement subscription gating for premium users.
  - AC: Latency targets validated; entitlement gating and fallback tested.
- [x] API-033 Implement market data streaming via WebRTC.
  - AC: Latency targets validated; entitlement gating and fallback tested.
- [x] API-034 Implement order update streaming via WebRTC.
  - AC: Latency targets validated; entitlement gating and fallback tested.

## FIX Protocol
- [x] API-035 Implement FIX 4.4 and 5.0 session support.
  - AC: FIX conformance tests pass; session recovery and drop-copy validated.
  - Spec draft (API-035..API-038): scope_tasks/specs/api_sdk/API-035_038_fix_api_spec.md
- [x] API-036 Implement FIX order entry and cancel flows.
  - AC: FIX conformance tests pass; session recovery and drop-copy validated.
- [x] API-037 Implement FIX market data subscriptions.
  - AC: FIX conformance tests pass; session recovery and drop-copy validated.
- [x] API-038 Implement drop-copy support for institutional clients.
  - AC: FIX conformance tests pass; session recovery and drop-copy validated.

## SDK Libraries
- [x] API-039 Implement Python SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
  - Spec draft (API-039..API-050): scope_tasks/specs/api_sdk/API-039_050_sdk_libraries_spec.md
- [x] API-040 Implement JavaScript/TypeScript SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-041 Implement Rust SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-042 Implement Go SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-043 Implement Java SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-044 Implement C# SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-045 Implement C++ SDK with typed clients.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-046 Implement auto-reconnect and retry logic in SDKs.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-047 Implement rate limit handling in SDKs.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-048 Implement async/await support where applicable.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-049 Implement event emitter pattern for stream SDKs.
  - AC: SDK parity tests pass against API; examples run; error handling verified.
- [x] API-050 Publish SDK documentation and examples.
  - AC: SDK parity tests pass against API; examples run; error handling verified.

## Access Control and Entitlements
- [x] API-051 Define entitlement enforcement contracts (error codes, headers, metadata).
  - AC: Contract spec published with examples and error mappings.
  - Spec draft (API-051..API-057): scope_tasks/specs/api_sdk/API-051_057_api_entitlements_spec.md
- [x] API-052 Implement REST entitlement middleware with policy cache and audit hooks.
  - AC: Middleware enforces entitlements with audit logs and cache metrics.
- [x] API-053 Implement WebSocket channel gating with dynamic entitlement refresh.
  - AC: Channel access updates on entitlement changes without reconnect.
- [x] API-054 Implement gRPC entitlement interceptors and FIX session gating.
  - AC: Unauthorized calls rejected with logged enforcement events.
- [x] API-055 Implement WebRTC entitlement gating and stream teardown.
  - AC: Streams terminate on revocation with clean teardown.
- [x] API-056 Implement premium data usage metering events.
  - AC: Usage events include user, product, and volume fields.
- [x] API-057 Implement billing and audit exports for premium data usage.
  - AC: Exports generated on schedule with retention policy.

## SDK Release and Quality
- [x] API-058 Implement SDK packaging pipelines (PyPI, npm, crates.io, Maven, NuGet).
  - AC: Packages build and publish in CI with smoke install tests.
  - Spec draft (API-058..API-061): scope_tasks/specs/api_sdk/API-058_061_sdk_release_spec.md
- [x] API-059 Implement release automation with semver and changelog generation.
  - AC: Release workflow bumps versions and generates changelog.
- [x] API-060 Implement SDK integration tests against staging environments.
  - AC: Integration tests run in CI and block release on failure.
- [x] API-061 Implement SDK compatibility matrix and deprecation policy.
  - AC: Compatibility matrix published with deprecation timelines.
