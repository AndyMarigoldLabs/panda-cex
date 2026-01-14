# Risk Management

## Platform Risk Controls - Market Integrity
- [x] RISK-001 Implement wash trading detection engine.
  - AC: Rules backtested on historical data; alerts create cases with audit logs and tunable thresholds.
  - Spec draft (RISK-001..RISK-005): scope_tasks/specs/risk_management/RISK-001_005_market_integrity_spec.md
- [x] RISK-002 Implement spoofing and layering detection rules.
  - AC: Rules backtested on historical data; alerts create cases with audit logs and tunable thresholds.
- [x] RISK-003 Implement market manipulation monitoring and alerts.
  - AC: Rules backtested on historical data; alerts create cases with audit logs and tunable thresholds.
- [x] RISK-004 Implement unusual activity alerts with triage queue.
  - AC: Rules backtested on historical data; alerts create cases with audit logs and tunable thresholds.
- [x] RISK-005 Implement cross-account collusion detection heuristics.
  - AC: Rules backtested on historical data; alerts create cases with audit logs and tunable thresholds.

## Platform Risk Controls - Price Protection
- [x] RISK-006 Implement price band reference calculations.
  - AC: Protections enforced in matching engine; stress tests validate triggers and alerting.
  - Spec draft (RISK-006..RISK-010): scope_tasks/specs/risk_management/RISK-006_010_price_protection_spec.md
- [x] RISK-007 Implement order price validation against bands.
  - AC: Protections enforced in matching engine; stress tests validate triggers and alerting.
- [x] RISK-008 Implement market order slippage protection.
  - AC: Protections enforced in matching engine; stress tests validate triggers and alerting.
- [x] RISK-009 Implement fat finger protection thresholds.
  - AC: Protections enforced in matching engine; stress tests validate triggers and alerting.
- [x] RISK-010 Implement auction mechanisms for extreme moves.
  - AC: Protections enforced in matching engine; stress tests validate triggers and alerting.

## Account Risk Controls - User Configurable
- [x] RISK-011 Implement daily loss limits per user.
  - AC: User limits enforced across API and engine with negative tests and audit logs.
  - Spec draft (RISK-011..RISK-015): scope_tasks/specs/risk_management/RISK-011_015_user_configurable_spec.md
- [x] RISK-012 Implement position size limits per user.
  - AC: User limits enforced across API and engine with negative tests and audit logs.
- [x] RISK-013 Implement leverage restrictions per user.
  - AC: User limits enforced across API and engine with negative tests and audit logs.
- [x] RISK-014 Implement trading kill switch for user accounts.
  - AC: User limits enforced across API and engine with negative tests and audit logs.
- [x] RISK-015 Implement withdrawal cooling periods per user.
  - AC: User limits enforced across API and engine with negative tests and audit logs.

## Account Risk Controls - Platform Enforced
- [x] RISK-016 Implement margin requirement enforcement hooks.
  - AC: Hard limits enforced across API and engine; bypass attempts rejected and logged.
  - Spec draft (RISK-016..RISK-020): scope_tasks/specs/risk_management/RISK-016_020_platform_enforced_spec.md
- [x] RISK-017 Implement platform position limit enforcement.
  - AC: Hard limits enforced across API and engine; bypass attempts rejected and logged.
- [x] RISK-018 Implement open order limit enforcement.
  - AC: Hard limits enforced across API and engine; bypass attempts rejected and logged.
- [x] RISK-019 Implement API rate limit enforcement.
  - AC: Hard limits enforced across API and engine; bypass attempts rejected and logged.
- [x] RISK-020 Implement concurrent session limit enforcement.
  - AC: Hard limits enforced across API and engine; bypass attempts rejected and logged.

## System Risk Controls
- [x] RISK-021 Implement hot wallet exposure limits.
  - AC: Limits enforced with approval-controlled configs and alerts on breaches.
  - Spec draft (RISK-021..RISK-025): scope_tasks/specs/risk_management/RISK-021_025_system_controls_spec.md
- [x] RISK-022 Implement automated rebalancing guardrails.
  - AC: Limits enforced with approval-controlled configs and alerts on breaches.
- [x] RISK-023 Implement multi-signature requirements by tier.
  - AC: Limits enforced with approval-controlled configs and alerts on breaches.
- [x] RISK-024 Implement time-locked withdrawals for large amounts.
  - AC: Limits enforced with approval-controlled configs and alerts on breaches.
- [x] RISK-025 Implement insurance fund accounting and reporting.
  - AC: Limits enforced with approval-controlled configs and alerts on breaches.
