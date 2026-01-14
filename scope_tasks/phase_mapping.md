# Phase to Task Mapping

This mapping assigns scope tasks to each implementation phase and lists primary dependencies as task IDs.

Notes
- Dependencies list only primary prerequisites; internal sub-dependencies are not exhaustive.
- Planning tasks remain in `scope_tasks/21_phases_roadmap.md`.

## Phase 1 - Foundation

### Platform foundation (gateways, services, data stores, tooling)
Tasks:
- INFRA-001, INFRA-002, INFRA-003, INFRA-004, INFRA-005, INFRA-006
- INFRA-019, INFRA-020, INFRA-021, INFRA-022, INFRA-023, INFRA-024
- INFRA-048, INFRA-049, INFRA-050, INFRA-051, INFRA-052, INFRA-053, INFRA-054
- INFRA-055, INFRA-056, INFRA-057, INFRA-058, INFRA-059, INFRA-060, INFRA-061, INFRA-062, INFRA-063, INFRA-064, INFRA-065, INFRA-066, INFRA-067, INFRA-068, INFRA-069
- INFRA-070, INFRA-071, INFRA-072, INFRA-073, INFRA-075
Dependencies:
- None

### Security and data protection baseline
Tasks:
- INFRA-025, INFRA-026, INFRA-027, INFRA-028
- INFRA-029, INFRA-030, INFRA-031, INFRA-032, INFRA-033
- SEC-001, SEC-002, SEC-003, SEC-004, SEC-005, SEC-006, SEC-007
- SEC-008, SEC-009, SEC-010, SEC-011, SEC-012
- SEC-020, SEC-021, SEC-022, SEC-023, SEC-024, SEC-025
- SEC-026, SEC-027, SEC-028, SEC-029, SEC-030
- SEC-031, SEC-032, SEC-033, SEC-034, SEC-035
Dependencies:
- INFRA-048, INFRA-052

### Observability baseline
Tasks:
- INFRA-034, INFRA-035, INFRA-036, INFRA-037, INFRA-038, INFRA-039, INFRA-040, INFRA-041, INFRA-042
Dependencies:
- INFRA-001, INFRA-005

### Matching engine core and execution
Tasks:
- CORE-001, CORE-002, CORE-003, CORE-004, CORE-005, CORE-006, CORE-007, CORE-008
- CORE-009, CORE-010, CORE-011, CORE-012, CORE-013, CORE-014
- CORE-037, CORE-038, CORE-039, CORE-040, CORE-041
- CORE-042, CORE-043, CORE-044, CORE-045, CORE-046, CORE-047
- CORE-062, CORE-063, CORE-064
Dependencies:
- INFRA-001, INFRA-005, INFRA-006, INFRA-019, INFRA-022
- SEC-001, SEC-008

### Basic order types
Tasks:
- CORE-015, CORE-016, CORE-017, CORE-018
Dependencies:
- CORE-009, CORE-010, CORE-037

### Market data (real-time and basic historical)
Tasks:
- CORE-048, CORE-049, CORE-050, CORE-051, CORE-052
- CORE-053, CORE-054, CORE-055, CORE-056
Dependencies:
- CORE-009, CORE-010, INFRA-020, INFRA-022

### Spot trading basics
Tasks:
- SPOT-001, SPOT-002, SPOT-003, SPOT-004, SPOT-005, SPOT-006, SPOT-007
- SPOT-008, SPOT-009, SPOT-010, SPOT-011, SPOT-012, SPOT-013, SPOT-014
- SPOT-015, SPOT-016, SPOT-017, SPOT-018
- SPOT-020, SPOT-021, SPOT-022, SPOT-025
Dependencies:
- CORE-015, CORE-016, CORE-037
- API-007, API-008, API-009

### User authentication and sessions
Tasks:
- USER-001, USER-002
- USER-014, USER-015, USER-016, USER-017, USER-018, USER-019
- USER-046
Dependencies:
- INFRA-019, INFRA-021
- SEC-031, SEC-033

### Access control and entitlements
Tasks:
- USER-051, USER-052, USER-053, USER-054, USER-055, USER-056
Dependencies:
- USER-014, USER-020
- COMP-002

### KYC Tier 1-2
Tasks:
- USER-020, USER-021, USER-022, USER-023, USER-024
Dependencies:
- USER-001, USER-002, USER-014

### Crypto wallet architecture and asset support (core assets)
Tasks:
- WAL-001, WAL-002, WAL-003, WAL-004, WAL-005
- WAL-006, WAL-007, WAL-008, WAL-009, WAL-010, WAL-011
- WAL-012, WAL-013, WAL-014, WAL-015, WAL-016
- WAL-017, WAL-018, WAL-019
- WAL-024, WAL-025, WAL-026, WAL-027, WAL-028, WAL-029, WAL-030
- WAL-041, WAL-042, WAL-043, WAL-044, WAL-048, WAL-050
Dependencies:
- SEC-020, SEC-021, SEC-026
- INFRA-019, INFRA-022

### Ledger and settlement foundation
Tasks:
- WAL-051, WAL-052, WAL-053, WAL-054, WAL-055, WAL-056, WAL-057, WAL-062
- FEE-023, FEE-024
Dependencies:
- WAL-017, WAL-024
- INFRA-019

### Crypto deposits and withdrawals
Tasks:
- PAY-025, PAY-026, PAY-027, PAY-028, PAY-029
- PAY-037, PAY-038, PAY-039, PAY-040, PAY-041, PAY-042
- PAY-043, PAY-044, PAY-045, PAY-046, PAY-047
- PAY-048, PAY-049, PAY-050, PAY-051
Dependencies:
- WAL-001, WAL-017, WAL-024
- USER-020, USER-021
- SEC-026, SEC-029

### REST and WebSocket APIs
Tasks:
- API-001, API-002, API-003, API-004, API-005, API-006, API-007, API-008, API-009
- API-010, API-011, API-012, API-013, API-014, API-015, API-016, API-017, API-018, API-019, API-020, API-021, API-022
- API-051, API-052, API-053
Dependencies:
- USER-014, USER-046
- CORE-048, CORE-049, CORE-051

### Basic web trading interface
Tasks:
- WEB-002, WEB-005, WEB-006
- WEB-009, WEB-010
Dependencies:
- API-010, API-017, API-018, API-019
- CORE-048, CORE-052

### Trading fee foundation
Tasks:
- FEE-001, FEE-002, FEE-003, FEE-004
Dependencies:
- SPOT-001, SPOT-008

### Baseline risk controls
Tasks:
- RISK-006, RISK-007, RISK-008, RISK-009, RISK-010
- RISK-016, RISK-017, RISK-018, RISK-019, RISK-020
Dependencies:
- CORE-042, CORE-043, CORE-044
- API-003, USER-016

### Compliance baseline and audit trail
Tasks:
- COMP-001, COMP-002, COMP-005
- COMP-026, COMP-027
Dependencies:
- USER-020, USER-022
- INFRA-040

### KPI instrumentation (engine and platform)
Tasks:
- KPI-001, KPI-002, KPI-003, KPI-004
- KPI-005, KPI-006, KPI-007, KPI-008, KPI-009, KPI-010
Dependencies:
- CORE-001, CORE-048
- INFRA-034, INFRA-036, INFRA-038

### Phase 1 planning and gates
Tasks:
- PHASE-001, PHASE-002, PHASE-003, PHASE-004, PHASE-005
Dependencies:
- None

## Phase 2 - Fiat Integration

### Fiat account and wallet support
Tasks:
- USER-041, USER-044, USER-045
- WAL-022
Dependencies:
- USER-001, USER-014
- WAL-017

### Fiat deposits
Tasks:
- PAY-001, PAY-002, PAY-003, PAY-004, PAY-005, PAY-006, PAY-007, PAY-008
- PAY-009, PAY-010, PAY-011, PAY-012, PAY-013
- PAY-014, PAY-015, PAY-016, PAY-017, PAY-018, PAY-019
- PAY-020, PAY-021, PAY-022, PAY-023, PAY-024
Dependencies:
- PAY-048, PAY-049, PAY-050, PAY-051
- USER-039, USER-040
- USER-044, WAL-022

### Fiat withdrawals
Tasks:
- PAY-030, PAY-031, PAY-032, PAY-033, PAY-034, PAY-035, PAY-036
Dependencies:
- PAY-048, PAY-049, PAY-050, PAY-051
- USER-021, WAL-022

### Fiat fee structure
Tasks:
- PAY-054, PAY-055, PAY-056, PAY-057
Dependencies:
- PAY-001, PAY-030

### Asset and pair lifecycle operations
Tasks:
- WAL-045, WAL-046, WAL-047, WAL-049
- SPOT-023, SPOT-024
Dependencies:
- WAL-041, WAL-048
- SPOT-022

### Full KYC tiers and AML integrations
Tasks:
- USER-025, USER-026, USER-027, USER-028, USER-029
- USER-030, USER-031, USER-032, USER-033, USER-034, USER-035, USER-036, USER-037, USER-038
- USER-039, USER-040
- COMP-003, COMP-004, COMP-006, COMP-007, COMP-008, COMP-009, COMP-010
- COMP-011, COMP-012, COMP-013, COMP-014, COMP-015
- COMP-035, COMP-036, COMP-037
Dependencies:
- USER-020, USER-022
- COMP-005

### Enhanced authentication and MFA
Tasks:
- USER-003, USER-004, USER-005, USER-006, USER-007
- USER-008, USER-009, USER-010, USER-011, USER-012, USER-013
Dependencies:
- USER-001, USER-014

### Notifications foundation
Tasks:
- SUP-016, SUP-017, SUP-018, SUP-019, SUP-020, SUP-021
Dependencies:
- USER-001, USER-014

### Account security and controls
Tasks:
- USER-047, USER-048, USER-049
Dependencies:
- USER-046
- SEC-029

### Mobile applications
Tasks:
- MOB-001, MOB-002, MOB-003, MOB-004, MOB-005
- MOB-006, MOB-007, MOB-008, MOB-009, MOB-010
- MOB-011, MOB-012, MOB-013, MOB-014, MOB-015
- MOB-016, MOB-017, MOB-018, MOB-019
Dependencies:
- API-001, API-010, API-017, API-018, API-019
- USER-001, USER-014

### Enhanced security and fraud controls
Tasks:
- SEC-013
- SEC-014, SEC-015, SEC-016, SEC-017, SEC-018, SEC-019
- SEC-036, SEC-037, SEC-038, SEC-039, SEC-040
Dependencies:
- SEC-001, SEC-008
- WAL-001, WAL-006

### System risk controls for fiat
Tasks:
- RISK-021, RISK-022, RISK-023, RISK-024
Dependencies:
- WAL-001, WAL-012
- PAY-030, PAY-037

### Payment dispute handling
Tasks:
- PAY-052, PAY-053
- INFRA-074
Dependencies:
- PAY-009, PAY-012
 - INFRA-070

### Reconciliation detail
Tasks:
- PAY-058, PAY-059, PAY-060, PAY-061, PAY-062
Dependencies:
- PAY-048, PAY-051
- WAL-051

### Ledger exports and fee reconciliation
Tasks:
- WAL-061
- FEE-025
Dependencies:
- WAL-051
- FEE-024

### Phase 2 planning and gates
Tasks:
- PHASE-006, PHASE-007, PHASE-008, PHASE-009, PHASE-010
Dependencies:
- None

## Phase 3 - Advanced Trading

### Advanced order types and modifiers
Tasks:
- CORE-019, CORE-020, CORE-021, CORE-022, CORE-023, CORE-024, CORE-025, CORE-026, CORE-027, CORE-028, CORE-029, CORE-030, CORE-031
- CORE-032, CORE-033, CORE-034
- CORE-036
Dependencies:
- CORE-015, CORE-016, CORE-017, CORE-018
- CORE-009, CORE-010

### Margin trading
Tasks:
- MARG-001, MARG-002, MARG-003, MARG-004, MARG-005
- MARG-006, MARG-007, MARG-008
- MARG-009, MARG-010, MARG-011, MARG-012, MARG-013
- MARG-014, MARG-015, MARG-016, MARG-017
- WAL-033
Dependencies:
- SPOT-001, SPOT-008
- CORE-036
- RISK-016, RISK-017

### Margin interest postings
Tasks:
- WAL-058
Dependencies:
- WAL-052
- MARG-001

### Market integrity and user-configurable risk controls
Tasks:
- RISK-001, RISK-002, RISK-003, RISK-004, RISK-005
- RISK-011, RISK-012, RISK-013, RISK-014, RISK-015
Dependencies:
- CORE-037, CORE-042
- API-001, API-010

### Internal transfers (accounts and scheduling)
Tasks:
- WAL-031, WAL-032, WAL-036, WAL-037, WAL-038, WAL-039, WAL-040
Dependencies:
- WAL-017, WAL-024
- USER-041, USER-046

### API enhancements (gRPC and FIX)
Tasks:
- API-023, API-024, API-025, API-026, API-027, API-028, API-029
- API-035, API-036, API-037, API-038
- API-054
Dependencies:
- API-001, API-010
- INFRA-004

### SDK libraries
Tasks:
- API-039, API-040, API-041, API-042, API-043, API-044, API-045
- API-046, API-047, API-048, API-049, API-050
- API-058, API-059, API-060, API-061
Dependencies:
- API-001, API-023

### Search infrastructure
Tasks:
- INFRA-076, INFRA-077, INFRA-078, INFRA-079
Dependencies:
- INFRA-048, INFRA-054

### Advanced web platform and account dashboard
Tasks:
- WEB-001, WEB-003, WEB-004, WEB-007, WEB-008
- WEB-011, WEB-012, WEB-013
- WEB-014, WEB-015, WEB-016, WEB-017, WEB-018, WEB-019, WEB-020
- SPOT-019
Dependencies:
- API-001, API-010, API-017
- CORE-053, CORE-054

### Fee discounts and referrals
Tasks:
- FEE-005, FEE-006, FEE-007, FEE-008, FEE-009
- FEE-018, FEE-019, FEE-020, FEE-021, FEE-022
Dependencies:
- FEE-001, FEE-002
- USER-046

### Support channels, SLA, and API docs
Tasks:
- SUP-001, SUP-002, SUP-003, SUP-004, SUP-005, SUP-006
- SUP-007, SUP-008, SUP-009
- SUP-014
- SUP-022, SUP-023, SUP-024, SUP-025, SUP-026
Dependencies:
- USER-001, USER-014
- API-001, API-007

### Account export and reporting
Tasks:
- USER-050
Dependencies:
- SPOT-015, SPOT-018
- PAY-048, PAY-051

### Asset expansion (DeFi and L2)
Tasks:
- WAL-020
Dependencies:
- WAL-017, WAL-018, WAL-019

### Phase 3 planning and gates
Tasks:
- PHASE-011, PHASE-012, PHASE-013, PHASE-014, PHASE-015
Dependencies:
- None

## Phase 4 - Derivatives

### Perpetual futures
Tasks:
- DERIV-001, DERIV-002, DERIV-003
- DERIV-004, DERIV-005, DERIV-006, DERIV-007, DERIV-008
- DERIV-009, DERIV-010, DERIV-011
- CORE-057, CORE-058, CORE-059, CORE-060, CORE-061
- CORE-035
Dependencies:
- MARG-001, MARG-006
- CORE-037, CORE-042
- RISK-006, RISK-010

### Dated futures
Tasks:
- DERIV-012, DERIV-013, DERIV-014, DERIV-015, DERIV-016, DERIV-017, DERIV-018
Dependencies:
- DERIV-001, DERIV-009

### Derivatives risk controls and insurance fund
Tasks:
- DERIV-036, DERIV-037, DERIV-038, DERIV-039, DERIV-040, DERIV-041, DERIV-042
- RISK-025
Dependencies:
- MARG-009, MARG-012
- RISK-001, RISK-006

### Derivatives ledger postings
Tasks:
- WAL-059
Dependencies:
- WAL-052
- DERIV-001

### Futures wallet transfers
Tasks:
- WAL-034
Dependencies:
- WAL-031, WAL-032

### Phase 4 planning and gates
Tasks:
- PHASE-016, PHASE-017, PHASE-018, PHASE-019, PHASE-020
Dependencies:
- None

## Phase 5 - Products

### Staking and savings
Tasks:
- YIELD-001, YIELD-002, YIELD-003, YIELD-004, YIELD-005
- YIELD-006, YIELD-007, YIELD-008, YIELD-009, YIELD-010, YIELD-011
- YIELD-012, YIELD-013, YIELD-014, YIELD-015, YIELD-016
- YIELD-017, YIELD-018, YIELD-019, YIELD-020
- YIELD-021, YIELD-022, YIELD-023, YIELD-024, YIELD-025
- YIELD-026, YIELD-027, YIELD-028, YIELD-029
- YIELD-030, YIELD-031, YIELD-032, YIELD-033, YIELD-034, YIELD-035
- WAL-035
Dependencies:
- WAL-001, WAL-017
- PAY-048, PAY-051

### Staking/yield ledger postings
Tasks:
- WAL-060
Dependencies:
- WAL-052
- YIELD-001

### Options trading
Tasks:
- DERIV-019, DERIV-020, DERIV-021, DERIV-022, DERIV-023
- DERIV-024, DERIV-025, DERIV-026
- DERIV-027, DERIV-028, DERIV-029, DERIV-030, DERIV-031, DERIV-032, DERIV-033, DERIV-034, DERIV-035
Dependencies:
- DERIV-036, DERIV-039
- CORE-057, CORE-058

### Launchpad
Tasks:
- LAUNCH-001, LAUNCH-002, LAUNCH-003, LAUNCH-004, LAUNCH-005
- LAUNCH-006, LAUNCH-007, LAUNCH-008, LAUNCH-009
- LAUNCH-010, LAUNCH-011, LAUNCH-012, LAUNCH-013, LAUNCH-014, LAUNCH-015
Dependencies:
- USER-020, USER-025
- TOKEN-001, TOKEN-004

### Native token launch
Tasks:
- TOKEN-001, TOKEN-002, TOKEN-003, TOKEN-004, TOKEN-005, TOKEN-006, TOKEN-007, TOKEN-008
- TOKEN-009, TOKEN-010, TOKEN-011, TOKEN-012, TOKEN-013, TOKEN-014, TOKEN-015, TOKEN-016, TOKEN-017, TOKEN-018, TOKEN-019
Dependencies:
- COMP-001, COMP-003
- WAL-017, WAL-018

### Institutional services (custody and API services)
Tasks:
- INST-007, INST-008, INST-009, INST-010, INST-011
- INST-012, INST-013, INST-014, INST-015, INST-016
- USER-042
Dependencies:
- WAL-001, WAL-006
- API-035, API-036
- USER-041

### Subscription tiers
Tasks:
- FEE-010, FEE-011, FEE-012, FEE-013, FEE-014, FEE-015, FEE-016, FEE-017
- FEE-026, FEE-027
Dependencies:
- FEE-001, FEE-005
- USER-046

### Premium data metering
Tasks:
- API-056, API-057
Dependencies:
- API-052
- FEE-010

### Education resources
Tasks:
- SUP-010, SUP-011, SUP-012, SUP-013, SUP-015
Dependencies:
- SUP-005

### Additional asset classes
Tasks:
- WAL-021, WAL-023
Dependencies:
- WAL-017

### Phase 5 planning and gates
Tasks:
- PHASE-021, PHASE-022, PHASE-023, PHASE-024, PHASE-025
Dependencies:
- None

## Phase 6 - Scale and Optimize

### WebRTC ultra-low latency
Tasks:
- API-030, API-031, API-032, API-033, API-034
- API-055
Dependencies:
- API-010, API-017, API-020
- INFRA-018

### Multi-region high availability and disaster recovery
Tasks:
- INFRA-007, INFRA-008, INFRA-009, INFRA-010, INFRA-011
- INFRA-043, INFRA-044, INFRA-045, INFRA-046, INFRA-047
Dependencies:
- INFRA-019, INFRA-024
- INFRA-048, INFRA-054

### Scaling optimizations and resiliency
Tasks:
- INFRA-012, INFRA-013, INFRA-014, INFRA-015, INFRA-016, INFRA-017, INFRA-018
- CORE-065
Dependencies:
- CORE-001, CORE-009
- INFRA-001, INFRA-019

### Full compliance suite
Tasks:
- COMP-016, COMP-017, COMP-018, COMP-019, COMP-020, COMP-021
- COMP-022, COMP-023, COMP-024, COMP-025
- COMP-028, COMP-029, COMP-030
- COMP-031, COMP-032, COMP-033, COMP-034
- COMP-038, COMP-039, COMP-040, COMP-041, COMP-042, COMP-043
Dependencies:
- COMP-026, COMP-027
- KPI-011, KPI-018

### Prime brokerage
Tasks:
- INST-001, INST-002, INST-003, INST-004, INST-005, INST-006
Dependencies:
- INST-007, INST-012
- MARG-001, MARG-006
- USER-042

### Advanced analytics and business KPIs
Tasks:
- KPI-011, KPI-012, KPI-013, KPI-014, KPI-015, KPI-016, KPI-017, KPI-018
- FEE-028
Dependencies:
- INFRA-023, INFRA-034

### Desktop trading app
Tasks:
- WEB-021, WEB-022, WEB-023
Dependencies:
- WEB-001, WEB-014
- API-001, API-010

### Managed accounts
Tasks:
- USER-043
Dependencies:
- USER-041, USER-042

### Phase 6 planning and gates
Tasks:
- PHASE-026, PHASE-027, PHASE-028, PHASE-029, PHASE-030
Dependencies:
- None
