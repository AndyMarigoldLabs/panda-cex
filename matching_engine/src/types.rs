use std::fmt;

use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use serde::{Deserialize, Serialize};

pub type CommandId = u64;
pub type OrderId = u64;
pub type AccountId = u64;
pub type TradingPair = u32;
pub type EventId = u64;
pub type MatchId = u64;
pub type Timestamp = u64;
pub type Price = u64;
pub type Quantity = u64;
pub type Version = u64;

pub const PRICE_SCALE: u64 = 100_000_000;
pub const QTY_SCALE: u64 = 100_000_000;

const PRICE_SCALE_DECIMALS: u32 = 8;
const QTY_SCALE_DECIMALS: u32 = 8;

pub fn parse_price(value: &str) -> Result<Price, String> {
    parse_fixed(value, PRICE_SCALE, PRICE_SCALE_DECIMALS)
}

pub fn format_price(value: Price) -> String {
    format_fixed(value, PRICE_SCALE, PRICE_SCALE_DECIMALS)
}

pub fn parse_quantity(value: &str) -> Result<Quantity, String> {
    parse_fixed(value, QTY_SCALE, QTY_SCALE_DECIMALS)
}

pub fn format_quantity(value: Quantity) -> String {
    format_fixed(value, QTY_SCALE, QTY_SCALE_DECIMALS)
}

fn parse_fixed(value: &str, scale: u64, decimals: u32) -> Result<u64, String> {
    let input = value.trim();
    if input.is_empty() {
        return Err("empty value".to_string());
    }

    let mut parts = input.split('.');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next();
    if parts.next().is_some() {
        return Err("invalid decimal format".to_string());
    }
    if int_part.is_empty() {
        return Err("invalid decimal format".to_string());
    }

    let int_value = int_part
        .parse::<u64>()
        .map_err(|_| "invalid decimal format".to_string())?;
    let mut frac_value = 0u64;
    if let Some(frac) = frac_part {
        if frac.len() > decimals as usize {
            return Err("too many decimal places".to_string());
        }
        if !frac.is_empty() {
            let parsed = frac
                .parse::<u64>()
                .map_err(|_| "invalid decimal format".to_string())?;
            let zeros = decimals.saturating_sub(frac.len() as u32);
            frac_value = parsed
                .checked_mul(10u64.pow(zeros))
                .ok_or_else(|| "decimal overflow".to_string())?;
        }
    }

    let scaled = int_value
        .checked_mul(scale)
        .ok_or_else(|| "decimal overflow".to_string())?;
    scaled
        .checked_add(frac_value)
        .ok_or_else(|| "decimal overflow".to_string())
}

fn format_fixed(value: u64, scale: u64, decimals: u32) -> String {
    let int_part = value / scale;
    let frac_part = value % scale;
    if frac_part == 0 {
        return int_part.to_string();
    }

    let mut frac = format!("{:0width$}", frac_part, width = decimals as usize);
    while frac.ends_with('0') {
        frac.pop();
    }
    format!("{int_part}.{frac}")
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Archive,
    RkyvSerialize,
    RkyvDeserialize,
)]
#[archive(check_bytes)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn opposite(self) -> Side {
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Archive,
    RkyvSerialize,
    RkyvDeserialize,
)]
#[archive(check_bytes)]
pub enum TimeInForce {
    Gtc,
    Ioc,
    Fok,
    Gtd,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Archive,
    RkyvSerialize,
    RkyvDeserialize,
)]
#[archive(check_bytes)]
pub enum EngineStatus {
    Active,
    Halted,
    Degraded,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NewOrder {
    pub order_id: OrderId,
    pub client_order_id: Option<String>,
    pub order_type: OrderType,
    pub side: Side,
    pub quantity: Quantity,
    pub price: Option<Price>,
    pub time_in_force: TimeInForce,
    pub expire_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CancelOrder {
    pub order_id: OrderId,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AmendOrder {
    pub order_id: OrderId,
    pub new_quantity: Option<Quantity>,
    pub new_price: Option<Price>,
    pub new_time_in_force: Option<TimeInForce>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MassCancelScope {
    Account,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MassCancel {
    pub scope: MassCancelScope,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SystemControl {
    Halt,
    Resume,
    Snapshot,
    ConfigVersionChange { new_version: Version },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandKind {
    NewOrder(NewOrder),
    CancelOrder(CancelOrder),
    AmendOrder(AmendOrder),
    MassCancel(MassCancel),
    SystemControl(SystemControl),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Command {
    pub command_id: CommandId,
    pub account_id: AccountId,
    pub trading_pair: TradingPair,
    pub timestamp: Timestamp,
    pub risk_version: Version,
    pub config_version: Version,
    pub kind: CommandKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookLevel {
    pub price: Price,
    pub total_qty: Quantity,
    pub order_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RejectReason {
    ConfigVersionMismatch,
    UnsupportedOrderType,
    UnsupportedTimeInForce,
    InvalidExpireAt,
    InvalidQuantity,
    InvalidPrice,
    OrderNotFound,
    AccountMismatch,
    EngineHalted,
    EngineDegraded,
    ConflictingPayload,
    CommandSeqMismatch,
    Unknown,
}

impl fmt::Display for RejectReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            RejectReason::ConfigVersionMismatch => "config_version_mismatch",
            RejectReason::UnsupportedOrderType => "unsupported_order_type",
            RejectReason::UnsupportedTimeInForce => "unsupported_time_in_force",
            RejectReason::InvalidExpireAt => "invalid_expire_at",
            RejectReason::InvalidQuantity => "invalid_quantity",
            RejectReason::InvalidPrice => "invalid_price",
            RejectReason::OrderNotFound => "order_not_found",
            RejectReason::AccountMismatch => "account_mismatch",
            RejectReason::EngineHalted => "engine_halted",
            RejectReason::EngineDegraded => "engine_degraded",
            RejectReason::ConflictingPayload => "conflicting_payload",
            RejectReason::CommandSeqMismatch => "command_seq_mismatch",
            RejectReason::Unknown => "unknown",
        };

        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    OrderAccepted {
        order_id: OrderId,
        order_type: OrderType,
        side: Side,
        quantity: Quantity,
        price: Option<Price>,
        time_in_force: TimeInForce,
    },
    OrderRejected {
        reason: RejectReason,
    },
    OrderResting {
        order_id: OrderId,
        remaining_qty: Quantity,
        price: Price,
    },
    OrderFilled {
        order_id: OrderId,
        filled_qty: Quantity,
        avg_price: Option<Price>,
    },
    OrderPartiallyFilled {
        order_id: OrderId,
        filled_qty: Quantity,
        remaining_qty: Quantity,
        avg_price: Option<Price>,
    },
    TradeExecuted {
        match_id: MatchId,
        price: Price,
        quantity: Quantity,
        maker_order_id: OrderId,
        taker_order_id: OrderId,
        maker_account_id: AccountId,
        taker_account_id: AccountId,
    },
    CancelAccepted {
        order_id: OrderId,
    },
    OrderCancelled {
        order_id: OrderId,
        remaining_qty: Quantity,
    },
    CancelRejected {
        order_id: OrderId,
        reason: RejectReason,
    },
    AmendAccepted {
        order_id: OrderId,
    },
    OrderAmended {
        order_id: OrderId,
        new_quantity: Quantity,
        new_price: Price,
    },
    AmendRejected {
        order_id: OrderId,
        reason: RejectReason,
    },
    MassCancelAccepted {
        cancelled: usize,
    },
    OrderExpired {
        order_id: OrderId,
    },
    BookSnapshot {
        bids: Vec<BookLevel>,
        asks: Vec<BookLevel>,
    },
    EngineStatus {
        status: EngineStatus,
        detail: Option<String>,
    },
    CommandRejected {
        reason: RejectReason,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub event_id: EventId,
    pub command_id: CommandId,
    pub command_seq: u64,
    pub event_seq: u64,
    pub event_index: u32,
    pub trading_pair: TradingPair,
    pub timestamp: Timestamp,
    pub kind: EventKind,
}
