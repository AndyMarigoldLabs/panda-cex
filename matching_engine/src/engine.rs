use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::log::{EventSink, LoggedCommand};
use crate::order_book::{MatchResult, Order, OrderBook};
use crate::snapshot::{compute_book_checksum, EngineSnapshot, SnapshotError, SnapshotMeta};
use crate::types::{
    AmendOrder, CancelOrder, Command, CommandId, CommandKind, EngineStatus, Event, EventKind,
    MatchId, MassCancel, NewOrder, OrderId, OrderType, Price, Quantity, RejectReason, Side,
    SystemControl, TimeInForce, Timestamp, TradingPair, Version,
};
use crate::wal::WalSink;

#[derive(Debug, PartialEq, Eq)]
pub enum EngineError {
    WrongTradingPair { expected: TradingPair, got: TradingPair },
    OutOfSequence { expected: u64, got: u64 },
    EventLogAppendFailed { reason: String },
    WalAppendFailed { reason: String },
    SnapshotFailed { reason: String },
}

#[derive(Debug, Clone)]
struct ProcessedCommand {
    command_seq: u64,
    command: Command,
    events: Vec<Event>,
}

struct ValidatedNewOrder {
    price: Option<Price>,
    expire_at: Option<Timestamp>,
}

#[derive(Debug)]
pub struct MatchingEngine {
    trading_pair: TradingPair,
    config_version: Version,
    status: EngineStatus,
    event_seq: u64,
    trade_seq: u64,
    next_command_seq: u64,
    engine_time: Timestamp,
    order_book: OrderBook,
    expirations: HashMap<Timestamp, Vec<OrderId>>,
    expiration_heap: BinaryHeap<Reverse<Timestamp>>,
    processed: HashMap<CommandId, ProcessedCommand>,
}

#[derive(Clone)]
struct RollbackSnapshot {
    status: EngineStatus,
    event_seq: u64,
    trade_seq: u64,
    next_command_seq: u64,
    engine_time: Timestamp,
    order_book: OrderBook,
    expirations: HashMap<Timestamp, Vec<OrderId>>,
    expiration_heap: BinaryHeap<Reverse<Timestamp>>,
    processed: HashMap<CommandId, ProcessedCommand>,
}

impl RollbackSnapshot {
    fn capture(engine: &MatchingEngine) -> Self {
        Self {
            status: engine.status,
            event_seq: engine.event_seq,
            trade_seq: engine.trade_seq,
            next_command_seq: engine.next_command_seq,
            engine_time: engine.engine_time,
            order_book: engine.order_book.clone(),
            expirations: engine.expirations.clone(),
            expiration_heap: engine.expiration_heap.clone(),
            processed: engine.processed.clone(),
        }
    }

    fn restore(engine: &mut MatchingEngine, snapshot: Self) {
        engine.status = snapshot.status;
        engine.event_seq = snapshot.event_seq;
        engine.trade_seq = snapshot.trade_seq;
        engine.next_command_seq = snapshot.next_command_seq;
        engine.engine_time = snapshot.engine_time;
        engine.order_book = snapshot.order_book;
        engine.expirations = snapshot.expirations;
        engine.expiration_heap = snapshot.expiration_heap;
        engine.processed = snapshot.processed;
    }
}

impl MatchingEngine {
    pub fn new(trading_pair: TradingPair, config_version: Version) -> Self {
        Self {
            trading_pair,
            config_version,
            status: EngineStatus::Active,
            event_seq: 0,
            trade_seq: 0,
            next_command_seq: 1,
            engine_time: 0,
            order_book: OrderBook::default(),
            expirations: HashMap::new(),
            expiration_heap: BinaryHeap::new(),
            processed: HashMap::new(),
        }
    }

    pub fn with_order_id_range(
        trading_pair: TradingPair,
        config_version: Version,
        order_id_base: OrderId,
        order_id_len: usize,
    ) -> Self {
        Self {
            trading_pair,
            config_version,
            status: EngineStatus::Active,
            event_seq: 0,
            trade_seq: 0,
            next_command_seq: 1,
            engine_time: 0,
            order_book: OrderBook::with_order_id_range(order_id_base, order_id_len),
            expirations: HashMap::new(),
            expiration_heap: BinaryHeap::new(),
            processed: HashMap::new(),
        }
    }

    pub fn trading_pair(&self) -> &TradingPair {
        &self.trading_pair
    }

    pub fn status(&self) -> EngineStatus {
        self.status
    }

    pub fn snapshot_state(&self, snapshot_id: u64) -> Result<EngineSnapshot, SnapshotError> {
        let order_book = self.order_book.snapshot_state();
        let book_checksum = compute_book_checksum(&order_book)?;
        let meta = SnapshotMeta {
            snapshot_id,
            trading_pair: self.trading_pair,
            config_version: self.config_version,
            status: self.status,
            last_command_seq: self.next_command_seq.saturating_sub(1),
            last_event_seq: self.event_seq,
            last_trade_seq: self.trade_seq,
            engine_time: self.engine_time,
            book_checksum,
        };
        Ok(EngineSnapshot::new(meta, order_book))
    }

    pub fn restore_from_snapshot(snapshot: EngineSnapshot) -> Result<Self, SnapshotError> {
        snapshot.validate()?;
        let (meta, order_book_snapshot) = snapshot.into_parts();
        let order_book = OrderBook::restore_from_snapshot(order_book_snapshot);
        let (expirations, expiration_heap) = rebuild_expirations(&order_book);
        Ok(Self {
            trading_pair: meta.trading_pair,
            config_version: meta.config_version,
            status: meta.status,
            event_seq: meta.last_event_seq,
            trade_seq: meta.last_trade_seq,
            next_command_seq: meta.last_command_seq.saturating_add(1),
            engine_time: meta.engine_time,
            order_book,
            expirations,
            expiration_heap,
            processed: HashMap::new(),
        })
    }

    pub fn apply(&mut self, logged: LoggedCommand) -> Result<Vec<Event>, EngineError> {
        if logged.command.trading_pair != self.trading_pair {
            return Err(EngineError::WrongTradingPair {
                expected: self.trading_pair.clone(),
                got: logged.command.trading_pair,
            });
        }

        if let Some(processed) = self.processed.get(&logged.command.command_id) {
            if logged.command != processed.command {
                return Ok(self.reject(&logged, RejectReason::ConflictingPayload));
            }
            if logged.command_seq != processed.command_seq {
                return Ok(self.reject(&logged, RejectReason::CommandSeqMismatch));
            }
            return Ok(processed.events.clone());
        }

        if logged.command_seq != self.next_command_seq {
            return Err(EngineError::OutOfSequence {
                expected: self.next_command_seq,
                got: logged.command_seq,
            });
        }

        self.advance_engine_time(logged.command.timestamp);
        let mut events = self.expire_orders();
        let command_events = self.process_new_command(&logged);
        events.extend(command_events.clone());
        self.processed.insert(
            logged.command.command_id.clone(),
            ProcessedCommand {
                command_seq: logged.command_seq,
                command: logged.command.clone(),
                events: command_events,
            },
        );
        self.next_command_seq += 1;

        Ok(events)
    }

    pub fn apply_with_log<L: EventSink>(
        &mut self,
        logged: LoggedCommand,
        event_log: &mut L,
    ) -> Result<Vec<Event>, EngineError> {
        let snapshot = RollbackSnapshot::capture(self);
        let logged_for_status = logged.clone();
        let events = self.apply(logged)?;
        if let Err(err) = event_log.append_all(&events) {
            RollbackSnapshot::restore(self, snapshot);
            self.status = EngineStatus::Degraded;
            self.advance_engine_time(logged_for_status.command.timestamp);
            let status_event = self.push_event_for(
                &logged_for_status.command.command_id,
                logged_for_status.command_seq,
                0,
                EventKind::EngineStatus {
                    status: self.status,
                    detail: Some("event_log_append_failed".to_string()),
                },
            );
            let _ = event_log.append_all(std::slice::from_ref(&status_event));
            return Err(EngineError::EventLogAppendFailed { reason: err.message });
        }

        Ok(events)
    }

    pub fn apply_with_wal<W: WalSink>(
        &mut self,
        logged: LoggedCommand,
        wal: &mut W,
    ) -> Result<Vec<Event>, EngineError> {
        let snapshot = RollbackSnapshot::capture(self);
        let logged_for_status = logged.clone();
        let events = self.apply(logged)?;
        if let Err(err) = wal.append_command_and_events(&logged_for_status, &events) {
            RollbackSnapshot::restore(self, snapshot);
            self.status = EngineStatus::Degraded;
            self.advance_engine_time(logged_for_status.command.timestamp);
            let status_event = self.push_event_for(
                &logged_for_status.command.command_id,
                logged_for_status.command_seq,
                0,
                EventKind::EngineStatus {
                    status: self.status,
                    detail: Some("wal_append_failed".to_string()),
                },
            );
            let _ = wal.append_events_only(std::slice::from_ref(&status_event));
            return Err(EngineError::WalAppendFailed { reason: err.message });
        }

        Ok(events)
    }

    fn process_new_command(&mut self, logged: &LoggedCommand) -> Vec<Event> {
        if (self.status == EngineStatus::Halted || self.status == EngineStatus::Degraded)
            && !matches!(
                logged.command.kind,
                CommandKind::SystemControl(SystemControl::Resume)
                    | CommandKind::SystemControl(SystemControl::Snapshot)
                    | CommandKind::SystemControl(SystemControl::ConfigVersionChange { .. })
            )
        {
            let reason = if self.status == EngineStatus::Degraded {
                RejectReason::EngineDegraded
            } else {
                RejectReason::EngineHalted
            };
            return self.reject(logged, reason);
        }

        if logged.command.config_version != self.config_version
            && !matches!(
                logged.command.kind,
                CommandKind::SystemControl(SystemControl::ConfigVersionChange { .. })
            )
        {
            return self.reject(logged, RejectReason::ConfigVersionMismatch);
        }

        match &logged.command.kind {
            CommandKind::NewOrder(new_order) => self.handle_new_order(logged, new_order),
            CommandKind::CancelOrder(cancel) => self.handle_cancel_order(logged, cancel),
            CommandKind::AmendOrder(amend) => self.handle_amend_order(logged, amend),
            CommandKind::MassCancel(mass_cancel) => self.handle_mass_cancel(logged, mass_cancel),
            CommandKind::SystemControl(control) => self.handle_system_control(logged, control),
        }
    }

    fn handle_new_order(&mut self, logged: &LoggedCommand, new_order: &NewOrder) -> Vec<Event> {
        let validated = match self.validate_new_order(new_order) {
            Ok(validated) => validated,
            Err(reason) => return self.reject(logged, reason),
        };

        let expire_at = validated.expire_at;

        let mut events = Vec::new();
        let mut event_index = 0;

        self.push_event(
            &mut events,
            logged,
            event_index,
            EventKind::OrderAccepted {
                order_id: new_order.order_id.clone(),
                order_type: new_order.order_type,
                side: new_order.side,
                quantity: new_order.quantity,
                price: new_order.price,
                time_in_force: new_order.time_in_force,
            },
        );
        event_index += 1;

        let taker_price = match new_order.order_type {
            OrderType::Limit => validated.price.unwrap_or(0),
            OrderType::Market => validated.price.unwrap_or_else(|| match new_order.side {
                Side::Buy => Price::MAX,
                Side::Sell => 0,
            }),
        };

        let mut taker = Order {
            order_id: new_order.order_id.clone(),
            account_id: logged.command.account_id.clone(),
            side: new_order.side,
            price: taker_price,
            original_qty: new_order.quantity,
            remaining_qty: new_order.quantity,
            time_in_force: new_order.time_in_force,
            timestamp: logged.command.timestamp,
            expire_at,
            origin_command_id: logged.command.command_id.clone(),
            origin_command_seq: logged.command_seq,
            next_event_index: 0,
            prev_idx: u32::MAX,
            next_idx: u32::MAX,
        };

        if new_order.time_in_force == TimeInForce::Fok {
            let available =
                self.order_book
                    .available_qty(taker.side, taker.price, taker.remaining_qty);
            if available < taker.remaining_qty {
                self.push_event(
                    &mut events,
                    logged,
                    event_index,
                    EventKind::OrderCancelled {
                        order_id: taker.order_id,
                        remaining_qty: taker.remaining_qty,
                    },
                );
                return events;
            }
        }

        let matches = self.order_book.match_order(&mut taker);
        let (filled_qty, filled_value) =
            self.emit_trade_events(logged, &mut events, &mut event_index, matches, &taker);

        if taker.remaining_qty == 0 {
            let avg_price = average_price(filled_qty, filled_value);
            self.push_event(
                &mut events,
                logged,
                event_index,
                EventKind::OrderFilled {
                    order_id: taker.order_id,
                    filled_qty,
                    avg_price,
                },
            );
        } else {
            let should_rest = matches!(
                new_order.order_type,
                OrderType::Limit
                    if matches!(new_order.time_in_force, TimeInForce::Gtc | TimeInForce::Gtd)
            );
            if should_rest {
                taker.next_event_index = event_index.saturating_add(1);
                if let Some(expire_at) = taker.expire_at {
                    self.track_expiration(&taker.order_id, expire_at);
                }
                self.order_book.insert(taker.clone());
                self.push_event(
                    &mut events,
                    logged,
                    event_index,
                    EventKind::OrderResting {
                        order_id: taker.order_id,
                        remaining_qty: taker.remaining_qty,
                        price: taker.price,
                    },
                );
            } else {
                self.push_event(
                    &mut events,
                    logged,
                    event_index,
                    EventKind::OrderCancelled {
                        order_id: taker.order_id,
                        remaining_qty: taker.remaining_qty,
                    },
                );
            }
        }

        events
    }

    fn handle_cancel_order(&mut self, logged: &LoggedCommand, cancel: &CancelOrder) -> Vec<Event> {
        let order = match self.order_book.get(&cancel.order_id) {
            Some(order) => order,
            None => return self.reject(logged, RejectReason::OrderNotFound),
        };

        if order.account_id != logged.command.account_id {
            return self.reject(logged, RejectReason::AccountMismatch);
        }

        let mut events = Vec::new();
        let mut event_index = 0;

        self.push_event(
            &mut events,
            logged,
            event_index,
            EventKind::CancelAccepted {
                order_id: cancel.order_id.clone(),
            },
        );
        event_index += 1;

        let removed = self
            .order_book
            .remove(&cancel.order_id)
            .unwrap_or(order);

        if let Some(expire_at) = removed.expire_at {
            self.untrack_expiration(&removed.order_id, expire_at);
        }

        self.push_event(
            &mut events,
            logged,
            event_index,
            EventKind::OrderCancelled {
                order_id: removed.order_id,
                remaining_qty: removed.remaining_qty,
            },
        );

        events
    }

    fn handle_amend_order(&mut self, logged: &LoggedCommand, amend: &AmendOrder) -> Vec<Event> {
        let existing = match self.order_book.get(&amend.order_id) {
            Some(order) => order,
            None => return self.reject(logged, RejectReason::OrderNotFound),
        };

        if existing.account_id != logged.command.account_id {
            return self.reject(logged, RejectReason::AccountMismatch);
        }

        if let Err(reason) = self.validate_amend_order(&existing, amend) {
            return self.reject(logged, reason);
        }

        let mut removed = self
            .order_book
            .remove(&amend.order_id)
            .unwrap_or(existing);

        if let Some(expire_at) = removed.expire_at {
            self.untrack_expiration(&removed.order_id, expire_at);
        }

        let filled_qty = removed.filled_qty();
        let new_total = amend.new_quantity.unwrap_or(removed.original_qty);
        let new_price = amend.new_price.unwrap_or(removed.price);
        let new_time_in_force = amend
            .new_time_in_force
            .unwrap_or(removed.time_in_force);

        let mut expire_at = removed.expire_at;
        if let Some(new_tif) = amend.new_time_in_force {
            match new_tif {
                TimeInForce::Gtc => expire_at = None,
                TimeInForce::Gtd => {}
                _ => {}
            }
        }

        removed.original_qty = new_total;
        removed.remaining_qty = new_total.saturating_sub(filled_qty);
        removed.price = new_price;
        removed.time_in_force = new_time_in_force;
        removed.timestamp = logged.command.timestamp;
        removed.expire_at = expire_at;
        removed.origin_command_id = logged.command.command_id.clone();
        removed.origin_command_seq = logged.command_seq;
        removed.next_event_index = 0;
        removed.prev_idx = u32::MAX;
        removed.next_idx = u32::MAX;

        let mut events = Vec::new();
        let mut event_index = 0;

        self.push_event(
            &mut events,
            logged,
            event_index,
            EventKind::AmendAccepted {
                order_id: amend.order_id.clone(),
            },
        );
        event_index += 1;

        let matches = if removed.remaining_qty > 0 {
            self.order_book.match_order(&mut removed)
        } else {
            Vec::new()
        };

        let (filled_qty_new, filled_value_new) =
            self.emit_trade_events(logged, &mut events, &mut event_index, matches, &removed);

        if removed.remaining_qty == 0 {
            let avg_price = average_price(filled_qty_new, filled_value_new);
            self.push_event(
                &mut events,
                logged,
                event_index,
                EventKind::OrderFilled {
                    order_id: removed.order_id,
                    filled_qty: removed.original_qty,
                    avg_price,
                },
            );
        } else {
            removed.next_event_index = event_index.saturating_add(1);
            if let Some(expire_at) = removed.expire_at {
                self.track_expiration(&removed.order_id, expire_at);
            }
            self.order_book.insert(removed.clone());
            self.push_event(
                &mut events,
                logged,
                event_index,
                EventKind::OrderAmended {
                    order_id: removed.order_id,
                    new_quantity: removed.remaining_qty,
                    new_price: removed.price,
                },
            );
        }

        events
    }

    fn handle_mass_cancel(
        &mut self,
        logged: &LoggedCommand,
        _mass_cancel: &MassCancel,
    ) -> Vec<Event> {
        let mut order_ids = self.order_book.orders_for_account(&logged.command.account_id);
        order_ids.sort();

        let mut events = Vec::new();
        let mut event_index = 0;

        self.push_event(
            &mut events,
            logged,
            event_index,
            EventKind::MassCancelAccepted {
                cancelled: order_ids.len(),
            },
        );
        event_index += 1;

        for order_id in order_ids {
            if let Some(removed) = self.order_book.remove(&order_id) {
                if let Some(expire_at) = removed.expire_at {
                    self.untrack_expiration(&removed.order_id, expire_at);
                }
                self.push_event(
                    &mut events,
                    logged,
                    event_index,
                    EventKind::OrderCancelled {
                        order_id: removed.order_id,
                        remaining_qty: removed.remaining_qty,
                    },
                );
                event_index += 1;
            }
        }

        events
    }

    fn handle_system_control(
        &mut self,
        logged: &LoggedCommand,
        control: &SystemControl,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let event_index = 0;

        let kind = match control {
            SystemControl::Halt => {
                self.status = EngineStatus::Halted;
                EventKind::EngineStatus {
                    status: self.status,
                    detail: Some("halted".to_string()),
                }
            }
            SystemControl::Resume => {
                self.status = EngineStatus::Active;
                EventKind::EngineStatus {
                    status: self.status,
                    detail: Some("resumed".to_string()),
                }
            }
            SystemControl::Snapshot => {
                let (bids, asks) = self.order_book.snapshot(None);
                EventKind::BookSnapshot { bids, asks }
            }
            SystemControl::ConfigVersionChange { new_version } => {
                if logged.command.config_version != self.config_version {
                    return self.reject(logged, RejectReason::ConfigVersionMismatch);
                }
                self.config_version = *new_version;
                EventKind::EngineStatus {
                    status: self.status,
                    detail: Some("config_version_change".to_string()),
                }
            }
        };

        self.push_event(&mut events, logged, event_index, kind);
        events
    }

    fn validate_new_order(&self, new_order: &NewOrder) -> Result<ValidatedNewOrder, RejectReason> {
        if new_order.quantity == 0 {
            return Err(RejectReason::InvalidQuantity);
        }

        let expire_at = match new_order.time_in_force {
            TimeInForce::Gtc => {
                if new_order.expire_at.is_some() {
                    return Err(RejectReason::InvalidExpireAt);
                }
                None
            }
            TimeInForce::Gtd => {
                let expire_at = new_order.expire_at.ok_or(RejectReason::InvalidExpireAt)?;
                if expire_at <= self.engine_time {
                    return Err(RejectReason::InvalidExpireAt);
                }
                Some(expire_at)
            }
            TimeInForce::Ioc | TimeInForce::Fok => {
                if new_order.expire_at.is_some() {
                    return Err(RejectReason::InvalidExpireAt);
                }
                None
            }
        };

        let price = match new_order.order_type {
            OrderType::Limit => match new_order.price {
                Some(price) if price > 0 => Some(price),
                _ => return Err(RejectReason::InvalidPrice),
            },
            OrderType::Market => match new_order.price {
                Some(price) if price > 0 => Some(price),
                Some(_) => return Err(RejectReason::InvalidPrice),
                None => None,
            },
        };

        Ok(ValidatedNewOrder { price, expire_at })
    }

    fn validate_amend_order(
        &self,
        existing: &Order,
        amend: &AmendOrder,
    ) -> Result<(), RejectReason> {
        if let Some(new_qty) = amend.new_quantity {
            if new_qty == 0 {
                return Err(RejectReason::InvalidQuantity);
            }
            if new_qty < existing.filled_qty() {
                return Err(RejectReason::InvalidQuantity);
            }
        }

        if let Some(new_price) = amend.new_price {
            if new_price == 0 {
                return Err(RejectReason::InvalidPrice);
            }
        }

        if let Some(new_tif) = amend.new_time_in_force {
            match new_tif {
                TimeInForce::Gtc => {}
                TimeInForce::Gtd => {
                    if existing.expire_at.is_none() {
                        return Err(RejectReason::InvalidExpireAt);
                    }
                }
                _ => return Err(RejectReason::UnsupportedTimeInForce),
            }
        }

        Ok(())
    }

    fn emit_trade_events(
        &mut self,
        logged: &LoggedCommand,
        events: &mut Vec<Event>,
        event_index: &mut u32,
        matches: Vec<MatchResult>,
        taker: &Order,
    ) -> (Quantity, u128) {
        let mut filled_qty: Quantity = 0;
        let mut filled_value: u128 = 0;
        let total_matched: Quantity = matches.iter().map(|match_result| match_result.quantity).sum();
        let mut remaining_qty = taker.remaining_qty.saturating_add(total_matched);

        for match_result in matches {
            filled_qty = filled_qty.saturating_add(match_result.quantity);
            filled_value = filled_value
                .saturating_add((match_result.quantity as u128) * (match_result.price as u128));

            let match_id = self.next_match_id();
            self.push_event(
                events,
                logged,
                *event_index,
                EventKind::TradeExecuted {
                    match_id,
                    price: match_result.price,
                    quantity: match_result.quantity,
                    maker_order_id: match_result.maker_order_id.clone(),
                    taker_order_id: taker.order_id.clone(),
                    maker_account_id: match_result.maker_account_id.clone(),
                    taker_account_id: taker.account_id.clone(),
                },
            );
            *event_index += 1;

            if match_result.maker_filled {
                if let Some(expire_at) = match_result.maker_expire_at {
                    self.untrack_expiration(&match_result.maker_order_id, expire_at);
                }
            }

            remaining_qty = remaining_qty.saturating_sub(match_result.quantity);
            if remaining_qty > 0 {
                let avg_price = average_price(filled_qty, filled_value);
                self.push_event(
                    events,
                    logged,
                    *event_index,
                    EventKind::OrderPartiallyFilled {
                        order_id: taker.order_id.clone(),
                        filled_qty,
                        remaining_qty,
                        avg_price,
                    },
                );
                *event_index += 1;
            }
        }

        (filled_qty, filled_value)
    }

    fn reject(&mut self, logged: &LoggedCommand, reason: RejectReason) -> Vec<Event> {
        let mut events = Vec::new();
        let kind = rejection_kind(&logged.command.kind, reason);
        self.push_event(&mut events, logged, 0, kind);
        events
    }

    fn push_event(
        &mut self,
        events: &mut Vec<Event>,
        logged: &LoggedCommand,
        event_index: u32,
        kind: EventKind,
    ) {
        let event = self.push_event_for(&logged.command.command_id, logged.command_seq, event_index, kind);
        events.push(event);
    }

    fn push_event_for(
        &mut self,
        command_id: &CommandId,
        command_seq: u64,
        event_index: u32,
        kind: EventKind,
    ) -> Event {
        self.event_seq += 1;
        let event_id = self.event_seq;

        Event {
            event_id,
            command_id: command_id.clone(),
            command_seq,
            event_seq: self.event_seq,
            event_index,
            trading_pair: self.trading_pair.clone(),
            timestamp: self.engine_time,
            kind,
        }
    }

    fn next_match_id(&mut self) -> MatchId {
        self.trade_seq += 1;
        self.trade_seq
    }

    fn advance_engine_time(&mut self, timestamp: Timestamp) {
        if timestamp > self.engine_time {
            self.engine_time = timestamp;
        }
    }

    fn expire_orders(&mut self) -> Vec<Event> {
        let mut events = Vec::new();

        loop {
            let expire_at = match self.expiration_heap.peek() {
                Some(Reverse(expire_at)) => *expire_at,
                None => break,
            };
            if expire_at > self.engine_time {
                break;
            }
            self.expiration_heap.pop();
            let order_ids = match self.expirations.remove(&expire_at) {
                Some(order_ids) => order_ids,
                None => continue,
            };
            for order_id in order_ids {
                if let Some(order) = self.order_book.remove(&order_id) {
                    let event = self.push_event_for(
                        &order.origin_command_id,
                        order.origin_command_seq,
                        order.next_event_index,
                        EventKind::OrderExpired {
                            order_id: order.order_id,
                        },
                    );
                    events.push(event);
                }
            }
        }

        events
    }

    fn track_expiration(&mut self, order_id: &OrderId, expire_at: Timestamp) {
        let entry = self.expirations.entry(expire_at).or_default();
        if entry.is_empty() {
            self.expiration_heap.push(Reverse(expire_at));
        }
        entry.push(order_id.clone());
    }

    fn untrack_expiration(&mut self, order_id: &OrderId, expire_at: Timestamp) {
        if let Some(order_ids) = self.expirations.get_mut(&expire_at) {
            if let Some(pos) = order_ids.iter().position(|id| id == order_id) {
                order_ids.remove(pos);
            }
            if order_ids.is_empty() {
                self.expirations.remove(&expire_at);
            }
        }
    }
}

fn rejection_kind(command_kind: &CommandKind, reason: RejectReason) -> EventKind {
    match command_kind {
        CommandKind::NewOrder(_) => EventKind::OrderRejected { reason },
        CommandKind::CancelOrder(cancel) => EventKind::CancelRejected {
            order_id: cancel.order_id.clone(),
            reason,
        },
        CommandKind::AmendOrder(amend) => EventKind::AmendRejected {
            order_id: amend.order_id.clone(),
            reason,
        },
        _ => EventKind::CommandRejected { reason },
    }
}

fn average_price(filled_qty: Quantity, filled_value: u128) -> Option<Price> {
    if filled_qty == 0 {
        None
    } else {
        Some((filled_value / filled_qty as u128) as Price)
    }
}

fn rebuild_expirations(
    order_book: &OrderBook,
) -> (HashMap<Timestamp, Vec<OrderId>>, BinaryHeap<Reverse<Timestamp>>) {
    let mut expirations: HashMap<Timestamp, Vec<OrderId>> = HashMap::new();
    let mut expiration_heap = BinaryHeap::new();

    for order in order_book.iter_orders() {
        if let Some(expire_at) = order.expire_at {
            let entry = expirations.entry(expire_at).or_default();
            if entry.is_empty() {
                expiration_heap.push(Reverse(expire_at));
            }
            entry.push(order.order_id);
        }
    }

    (expirations, expiration_heap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AccountId;
    use crate::log::CommandLog;
    use crate::types::Side;

    fn new_order_command(
        command_id: CommandId,
        account_id: AccountId,
        trading_pair: TradingPair,
        order_id: OrderId,
        side: Side,
        price: Price,
        quantity: Quantity,
        command_seq: u64,
    ) -> LoggedCommand {
        let command = Command {
            command_id,
            account_id,
            trading_pair,
            timestamp: command_seq,
            risk_version: 1,
            config_version: 1,
            kind: CommandKind::NewOrder(NewOrder {
                order_id,
                client_order_id: None,
                order_type: OrderType::Limit,
                side,
                quantity,
                price: Some(price),
                time_in_force: TimeInForce::Gtc,
                expire_at: None,
            }),
        };

        LoggedCommand { command_seq, command }
    }

    #[test]
    fn deterministic_replay_produces_identical_events() {
        let pair = 1;
        let mut log = CommandLog::default();

        let cmd1 = Command {
            command_id: 1,
            account_id: 10,
            trading_pair: pair,
            timestamp: 1,
            risk_version: 1,
            config_version: 1,
            kind: CommandKind::NewOrder(NewOrder {
                order_id: 100,
                client_order_id: None,
                order_type: OrderType::Limit,
                side: Side::Sell,
                quantity: 5,
                price: Some(100),
                time_in_force: TimeInForce::Gtc,
                expire_at: None,
            }),
        };

        let cmd2 = Command {
            command_id: 2,
            account_id: 20,
            trading_pair: pair,
            timestamp: 2,
            risk_version: 1,
            config_version: 1,
            kind: CommandKind::NewOrder(NewOrder {
                order_id: 200,
                client_order_id: None,
                order_type: OrderType::Limit,
                side: Side::Buy,
                quantity: 5,
                price: Some(100),
                time_in_force: TimeInForce::Gtc,
                expire_at: None,
            }),
        };

        let logged1 = log.append(cmd1);
        let logged2 = log.append(cmd2);

        let mut engine_a = MatchingEngine::new(pair, 1);
        let mut engine_b = MatchingEngine::new(pair, 1);

        let mut events_a = Vec::new();
        events_a.extend(engine_a.apply(logged1.clone()).unwrap());
        events_a.extend(engine_a.apply(logged2.clone()).unwrap());

        let mut events_b = Vec::new();
        events_b.extend(engine_b.apply(logged1).unwrap());
        events_b.extend(engine_b.apply(logged2).unwrap());

        assert_eq!(events_a, events_b);
    }

    #[test]
    fn idempotent_duplicate_command_returns_same_events() {
        let pair = 2;
        let mut engine = MatchingEngine::new(pair, 1);

        let logged = new_order_command(
            1,
            10,
            pair,
            100,
            Side::Buy,
            200,
            10,
            1,
        );

        let events_first = engine.apply(logged.clone()).unwrap();
        let event_seq_after_first = engine.event_seq;
        let events_second = engine.apply(logged).unwrap();

        assert_eq!(events_first, events_second);
        assert_eq!(engine.event_seq, event_seq_after_first);
    }

    #[test]
    fn event_order_for_fill_sequence_is_deterministic() {
        let pair = 3;
        let mut engine = MatchingEngine::new(pair, 1);

        let sell = new_order_command(
            1,
            10,
            pair,
            100,
            Side::Sell,
            50,
            3,
            1,
        );

        let buy = new_order_command(
            2,
            20,
            pair,
            200,
            Side::Buy,
            50,
            3,
            2,
        );

        engine.apply(sell).unwrap();
        let events = engine.apply(buy).unwrap();

        let kinds: Vec<&EventKind> = events.iter().map(|event| &event.kind).collect();
        assert!(matches!(kinds[0], EventKind::OrderAccepted { .. }));
        assert!(matches!(kinds[1], EventKind::TradeExecuted { .. }));
        assert!(matches!(kinds[2], EventKind::OrderFilled { .. }));

        for window in events.windows(2) {
            assert!(window[0].event_seq < window[1].event_seq);
            assert!(window[0].event_index < window[1].event_index);
        }
    }

    #[test]
    fn out_of_sequence_command_returns_error() {
        let pair = 4;
        let mut engine = MatchingEngine::new(pair, 1);

        let logged = new_order_command(
            1,
            10,
            pair,
            100,
            Side::Buy,
            10,
            1,
            2,
        );

        let result = engine.apply(logged);
        assert!(matches!(
            result,
            Err(EngineError::OutOfSequence { expected: 1, got: 2 })
        ));
    }

    #[test]
    fn gtd_order_expires_before_next_command_at_same_time() {
        let pair = 5;
        let mut engine = MatchingEngine::new(pair, 1);

        let cmd1 = Command {
            command_id: 1,
            account_id: 10,
            trading_pair: pair,
            timestamp: 1,
            risk_version: 1,
            config_version: 1,
            kind: CommandKind::NewOrder(NewOrder {
                order_id: 100,
                client_order_id: None,
                order_type: OrderType::Limit,
                side: Side::Sell,
                quantity: 5,
                price: Some(100),
                time_in_force: TimeInForce::Gtd,
                expire_at: Some(5),
            }),
        };

        let cmd2 = Command {
            command_id: 2,
            account_id: 20,
            trading_pair: pair,
            timestamp: 5,
            risk_version: 1,
            config_version: 1,
            kind: CommandKind::NewOrder(NewOrder {
                order_id: 200,
                client_order_id: None,
                order_type: OrderType::Limit,
                side: Side::Buy,
                quantity: 1,
                price: Some(100),
                time_in_force: TimeInForce::Gtc,
                expire_at: None,
            }),
        };

        let events_first = engine
            .apply(LoggedCommand {
                command_seq: 1,
                command: cmd1,
            })
            .unwrap();

        assert!(matches!(
            events_first.last().map(|event| &event.kind),
            Some(EventKind::OrderResting { .. })
        ));

        let events_second = engine
            .apply(LoggedCommand {
                command_seq: 2,
                command: cmd2,
            })
            .unwrap();

        assert!(matches!(events_second[0].kind, EventKind::OrderExpired { .. }));
        assert_eq!(events_second[0].command_id, 1);
        assert_eq!(events_second[0].command_seq, 1);
        assert_eq!(events_second[0].event_index, 2);
        assert!(matches!(
            events_second[1].kind,
            EventKind::OrderAccepted { .. }
        ));
    }

    #[test]
    fn partial_fill_emits_order_partially_filled_before_resting() {
        let pair = 6;
        let mut engine = MatchingEngine::new(pair, 1);

        let sell = new_order_command(
            1,
            10,
            pair,
            100,
            Side::Sell,
            100,
            3,
            1,
        );

        let buy = new_order_command(
            2,
            20,
            pair,
            200,
            Side::Buy,
            100,
            5,
            2,
        );

        engine.apply(sell).unwrap();
        let events = engine.apply(buy).unwrap();

        let kinds: Vec<&EventKind> = events.iter().map(|event| &event.kind).collect();
        assert!(matches!(kinds[0], EventKind::OrderAccepted { .. }));
        assert!(matches!(kinds[1], EventKind::TradeExecuted { .. }));
        assert!(matches!(kinds[2], EventKind::OrderPartiallyFilled { .. }));
        assert!(matches!(kinds[3], EventKind::OrderResting { .. }));
    }

    #[test]
    fn amend_order_emits_order_amended_when_resting() {
        let pair = 7;
        let mut engine = MatchingEngine::new(pair, 1);

        let create = new_order_command(
            1,
            10,
            pair,
            100,
            Side::Sell,
            120,
            4,
            1,
        );

        engine.apply(create).unwrap();

        let amend = Command {
            command_id: 2,
            account_id: 10,
            trading_pair: pair,
            timestamp: 2,
            risk_version: 1,
            config_version: 1,
            kind: CommandKind::AmendOrder(AmendOrder {
                order_id: 100,
                new_quantity: Some(3),
                new_price: Some(110),
                new_time_in_force: None,
            }),
        };

        let events = engine
            .apply(LoggedCommand {
                command_seq: 2,
                command: amend,
            })
            .unwrap();

        let kinds: Vec<&EventKind> = events.iter().map(|event| &event.kind).collect();
        assert!(matches!(kinds[0], EventKind::AmendAccepted { .. }));
        assert!(matches!(kinds[1], EventKind::OrderAmended { .. }));
    }
}
