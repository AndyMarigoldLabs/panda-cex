use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use matching_engine::{
    output_ring, spsc_ring, AccountId, AmendOrder, CancelOrder, Command, CommandId, CommandKind,
    EngineError, Event, EventKind, LoggedCommand, MatchingEngine, NewOrder, OrderId, OrderType,
    OutputFanout, Price, Quantity, Sequencer, SequencerError, Side, SnapshotMeta, SpscConsumer,
    TimeInForce, TradingPair, Wal, WalConfig, WalError, WalSink,
};
use serde::Serialize;

#[global_allocator]
static GLOBAL_ALLOC: CountingAllocator = CountingAllocator::new();

const COMMAND_RING_CAPACITY: usize = 524_288;
const OUTPUT_RING_CAPACITY: usize = 262_144;
const WAL_BYTES_PER_COMMAND: usize = 512;
const MIN_WAL_CAPACITY_BYTES: usize = 64 * 1024 * 1024;
const MEMORY_RECORD_BYTES: usize = 128;

struct CountingAllocator {
    allocated: std::sync::atomic::AtomicU64,
    deallocated: std::sync::atomic::AtomicU64,
    allocations: std::sync::atomic::AtomicU64,
    deallocations: std::sync::atomic::AtomicU64,
}

impl CountingAllocator {
    const fn new() -> Self {
        Self {
            allocated: std::sync::atomic::AtomicU64::new(0),
            deallocated: std::sync::atomic::AtomicU64::new(0),
            allocations: std::sync::atomic::AtomicU64::new(0),
            deallocations: std::sync::atomic::AtomicU64::new(0),
        }
    }

    fn snapshot(&self) -> AllocSnapshot {
        AllocSnapshot {
            allocated: self.allocated.load(std::sync::atomic::Ordering::Relaxed),
            deallocated: self.deallocated.load(std::sync::atomic::Ordering::Relaxed),
            allocations: self.allocations.load(std::sync::atomic::Ordering::Relaxed),
            deallocations: self.deallocations.load(std::sync::atomic::Ordering::Relaxed),
        }
    }
}

struct AllocSnapshot {
    allocated: u64,
    deallocated: u64,
    allocations: u64,
    deallocations: u64,
}

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if !ptr.is_null() {
            self.allocated
                .fetch_add(layout.size() as u64, std::sync::atomic::Ordering::Relaxed);
            self.allocations
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        self.deallocated
            .fetch_add(layout.size() as u64, std::sync::atomic::Ordering::Relaxed);
        self.deallocations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = System.realloc(ptr, layout, new_size);
        if !new_ptr.is_null() {
            self.deallocated
                .fetch_add(layout.size() as u64, std::sync::atomic::Ordering::Relaxed);
            self.allocated
                .fetch_add(new_size as u64, std::sync::atomic::Ordering::Relaxed);
            self.deallocations
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.allocations
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        new_ptr
    }
}

#[derive(Clone)]
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        let mut z = self.state.wrapping_add(0x9E3779B97F4A7C15);
        self.state = z;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    fn gen_range_u64(&mut self, start: u64, end: u64) -> u64 {
        if start >= end {
            return start;
        }
        let span = end - start;
        start + (self.next_u64() % span)
    }

    fn gen_range_inclusive_u64(&mut self, start: u64, end: u64) -> u64 {
        if start >= end {
            return start;
        }
        let span = end - start + 1;
        start + (self.next_u64() % span)
    }

    fn gen_usize(&mut self, max: usize) -> usize {
        if max == 0 {
            return 0;
        }
        (self.next_u64() as usize) % max
    }

    fn gen_bool(&mut self) -> bool {
        (self.next_u64() & 1) == 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scenario {
    Baseline,
    TradeHeavy,
    Mixed,
    MultiPair,
    RecoveryWarmup,
}

impl Scenario {
    fn from_str(value: &str) -> Option<Self> {
        match value {
            "baseline" => Some(Self::Baseline),
            "trade-heavy" => Some(Self::TradeHeavy),
            "mixed" => Some(Self::Mixed),
            "multi-pair" => Some(Self::MultiPair),
            "recovery-warmup" => Some(Self::RecoveryWarmup),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Scenario::Baseline => "baseline",
            Scenario::TradeHeavy => "trade-heavy",
            Scenario::Mixed => "mixed",
            Scenario::MultiPair => "multi-pair",
            Scenario::RecoveryWarmup => "recovery-warmup",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LogMode {
    None,
    Memory,
    Durable,
}

impl LogMode {
    fn from_str(value: &str) -> Option<Self> {
        match value {
            "none" => Some(Self::None),
            "memory" => Some(Self::Memory),
            "durable" => Some(Self::Durable),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            LogMode::None => "none",
            LogMode::Memory => "memory",
            LogMode::Durable => "durable",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct MixWeights {
    new_resting: u32,
    aggressive: u32,
    cancel: u32,
    amend: u32,
}

impl MixWeights {
    fn total(&self) -> u32 {
        self.new_resting + self.aggressive + self.cancel + self.amend
    }
}

#[derive(Clone, Copy, Debug)]
struct StageDelays {
    ingress_us: u64,
    validation_us: u64,
    command_log_us: u64,
    event_log_us: u64,
    publish_us: u64,
}

impl Default for StageDelays {
    fn default() -> Self {
        Self {
            ingress_us: 0,
            validation_us: 0,
            command_log_us: 0,
            event_log_us: 0,
            publish_us: 0,
        }
    }
}

struct ScenarioMix {
    baseline: MixWeights,
    trade_heavy: MixWeights,
    mixed: MixWeights,
}

struct BenchConfig {
    scenario: Scenario,
    pairs: usize,
    commands: u64,
    warmup_commands: u64,
    duration: Option<Duration>,
    seed: u64,
    book_depth: usize,
    log_mode: LogMode,
    event_log_cap: usize,
    durable_path: String,
    fsync: bool,
    sample_every: u64,
    queue_depth_limit: usize,
    gate: bool,
    p99_target_us: u64,
    throughput_target: f64,
    gate_slack_pct: f64,
    scenario_mix: ScenarioMix,
    mix_override: Option<MixWeights>,
    pin_core: Option<usize>,
    mid_price: Price,
    spread: Price,
    price_variance: Price,
    qty_min: Quantity,
    qty_max: Quantity,
    accounts: usize,
    stage_delays: StageDelays,
}

impl Default for BenchConfig {
    fn default() -> Self {
        Self {
            scenario: Scenario::Baseline,
            pairs: 1,
            commands: 5_000_000,
            warmup_commands: 0,
            duration: None,
            seed: 1,
            book_depth: 1_000,
            log_mode: LogMode::Memory,
            event_log_cap: 0,
            durable_path: "latency_bench_wal.log".to_string(),
            fsync: false,
            sample_every: 1,
            queue_depth_limit: COMMAND_RING_CAPACITY / 2,
            gate: true,
            p99_target_us: 100,
            throughput_target: 5_000_000.0,
            gate_slack_pct: 10.0,
            scenario_mix: ScenarioMix {
                baseline: MixWeights {
                    new_resting: 70,
                    aggressive: 0,
                    cancel: 30,
                    amend: 0,
                },
                trade_heavy: MixWeights {
                    new_resting: 20,
                    aggressive: 80,
                    cancel: 0,
                    amend: 0,
                },
                mixed: MixWeights {
                    new_resting: 40,
                    aggressive: 20,
                    cancel: 20,
                    amend: 20,
                },
            },
            mix_override: None,
            pin_core: None,
            mid_price: 10_000,
            spread: 10,
            price_variance: 50,
            qty_min: 1,
            qty_max: 10,
            accounts: 100,
            stage_delays: StageDelays::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Action {
    NewResting { side: Side },
    NewAggressive { side: Side },
    Cancel,
    Amend,
}

#[derive(Clone, Debug)]
struct PendingOrder {
    order_id: OrderId,
    account_id: AccountId,
    side: Side,
}

struct PendingCommand {
    started_at: Instant,
    sample: bool,
}

#[derive(Clone, Debug)]
struct LiveOrderMeta {
    account_id: AccountId,
    side: Side,
    price: Price,
    remaining_qty: Quantity,
    position: usize,
}

struct LiveOrders {
    meta: HashMap<OrderId, LiveOrderMeta>,
    buy_ids: Vec<OrderId>,
    sell_ids: Vec<OrderId>,
}

impl LiveOrders {
    fn new() -> Self {
        Self {
            meta: HashMap::new(),
            buy_ids: Vec::new(),
            sell_ids: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.meta.len()
    }

    fn count_side(&self, side: Side) -> usize {
        match side {
            Side::Buy => self.buy_ids.len(),
            Side::Sell => self.sell_ids.len(),
        }
    }

    fn insert_or_update(
        &mut self,
        order_id: OrderId,
        account_id: AccountId,
        side: Side,
        price: Price,
        remaining_qty: Quantity,
    ) {
        if let Some(existing) = self.meta.get_mut(&order_id) {
            existing.price = price;
            existing.remaining_qty = remaining_qty;
            return;
        }

        let position = match side {
            Side::Buy => {
                let pos = self.buy_ids.len();
                self.buy_ids.push(order_id);
                pos
            }
            Side::Sell => {
                let pos = self.sell_ids.len();
                self.sell_ids.push(order_id);
                pos
            }
        };

        self.meta.insert(
            order_id,
            LiveOrderMeta {
                account_id,
                side,
                price,
                remaining_qty,
                position,
            },
        );
    }

    fn update_on_trade(&mut self, order_id: &OrderId, quantity: Quantity) {
        let remaining = if let Some(meta) = self.meta.get_mut(order_id) {
            meta.remaining_qty = meta.remaining_qty.saturating_sub(quantity);
            meta.remaining_qty
        } else {
            return;
        };

        if remaining == 0 {
            self.remove(order_id);
        }
    }

    fn update_on_amend(&mut self, order_id: &OrderId, new_qty: Quantity, new_price: Price) {
        if let Some(meta) = self.meta.get_mut(order_id) {
            meta.remaining_qty = new_qty;
            meta.price = new_price;
        }
    }

    fn remove(&mut self, order_id: &OrderId) -> Option<LiveOrderMeta> {
        let meta = self.meta.remove(order_id)?;
        let ids = match meta.side {
            Side::Buy => &mut self.buy_ids,
            Side::Sell => &mut self.sell_ids,
        };
        let idx = meta.position;
        if let Some(last) = ids.pop() {
            if idx < ids.len() {
                ids[idx] = last;
                if let Some(entry) = self.meta.get_mut(&last) {
                    entry.position = idx;
                }
            }
        }
        Some(meta)
    }

    fn pick_any(&self, rng: &mut Rng) -> Option<(&OrderId, &LiveOrderMeta)> {
        let total = self.buy_ids.len() + self.sell_ids.len();
        if total == 0 {
            return None;
        }
        let idx = rng.gen_usize(total);
        let order_id = if idx < self.buy_ids.len() {
            &self.buy_ids[idx]
        } else {
            &self.sell_ids[idx - self.buy_ids.len()]
        };
        self.meta.get_key_value(order_id).map(|(id, meta)| (id, meta))
    }
}

struct PairState {
    pair: TradingPair,
    sequencer: Sequencer,
    output_rx: SpscConsumer<Event>,
    command_seq: u64,
    order_seq: u64,
    timestamp: u64,
    rng: Rng,
    live_orders: LiveOrders,
    pending_orders: HashMap<OrderId, PendingOrder>,
    pending_orders_by_command: HashMap<CommandId, OrderId>,
    pending_commands: HashMap<CommandId, PendingCommand>,
}

impl PairState {
    fn new(
        pair: TradingPair,
        seed: u64,
        sequencer: Sequencer,
        output_rx: SpscConsumer<Event>,
    ) -> Self {
        Self {
            pair,
            sequencer,
            output_rx,
            command_seq: 0,
            order_seq: 0,
            timestamp: 0,
            rng: Rng::new(seed),
            live_orders: LiveOrders::new(),
            pending_orders: HashMap::new(),
            pending_orders_by_command: HashMap::new(),
            pending_commands: HashMap::new(),
        }
    }

    fn next_timestamp(&mut self) -> u64 {
        self.timestamp += 1;
        self.timestamp
    }

    fn next_order_id(&mut self) -> OrderId {
        self.order_seq += 1;
        ((self.pair as u64) << 32) | self.order_seq
    }

    fn next_command_id(&mut self) -> CommandId {
        self.command_seq += 1;
        ((self.pair as u64) << 32) | self.command_seq
    }
}

struct EngineHandle {
    stop: Arc<AtomicBool>,
    processed: Arc<AtomicU64>,
    join: Option<JoinHandle<Result<EngineThreadReport, EngineError>>>,
}

struct EngineThreadReport {
    matching_latencies: Vec<u64>,
    events: u64,
    trades: u64,
    dropped_events: u64,
}

struct BenchRunner {
    config: BenchConfig,
    accounts: Vec<AccountId>,
    pairs: Vec<PairState>,
    engine_handles: Vec<EngineHandle>,
    record_flag: Arc<AtomicBool>,
    record_epoch: Arc<AtomicU64>,
}

struct BenchReport {
    processed: u64,
    events: u64,
    trades: u64,
    duration: Duration,
    matching_latencies: Vec<u64>,
    command_latencies: Vec<u64>,
    max_live_orders: usize,
    max_queue_depth: usize,
    dropped_events: u64,
    alloc_start: AllocSnapshot,
    alloc_end: AllocSnapshot,
    telemetry_start: Option<TelemetrySnapshot>,
    telemetry_end: Option<TelemetrySnapshot>,
}

fn main() {
    let mut config = match parse_args() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("error: {err}");
            print_usage();
            std::process::exit(2);
        }
    };

    if config.scenario == Scenario::RecoveryWarmup && config.warmup_commands == 0 {
        config.warmup_commands = 100_000;
    }

    if let Some(mix) = config.mix_override.take() {
        match config.scenario {
            Scenario::Baseline => config.scenario_mix.baseline = mix,
            Scenario::TradeHeavy => config.scenario_mix.trade_heavy = mix,
            Scenario::Mixed | Scenario::MultiPair | Scenario::RecoveryWarmup => {
                config.scenario_mix.mixed = mix
            }
        }
    }

    let mut runner = match BenchRunner::new(config) {
        Ok(runner) => runner,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(2);
        }
    };
    if let Err(err) = runner.seed_books() {
        eprintln!("seed failed: {err}");
        runner.shutdown();
        std::process::exit(1);
    }
    if runner.config.warmup_commands > 0 {
        if let Err(err) = runner.run_phase(runner.config.warmup_commands, false) {
            eprintln!("warmup failed: {err}");
            runner.shutdown();
            std::process::exit(1);
        }
    }

    let report = match runner.run_phase(runner.config.commands, true) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("benchmark failed: {err}");
            runner.shutdown();
            std::process::exit(1);
        }
    };

    let exit_code = render_report(&runner.config, report);
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}

impl BenchRunner {
    fn new(config: BenchConfig) -> Result<Self, String> {
        let accounts = (0..config.accounts)
            .map(|idx| idx as AccountId + 1)
            .collect::<Vec<_>>();
        let record_flag = Arc::new(AtomicBool::new(false));
        let record_epoch = Arc::new(AtomicU64::new(0));
        let mut pairs = Vec::with_capacity(config.pairs);
        let mut engine_handles = Vec::with_capacity(config.pairs);

        for idx in 0..config.pairs {
            let pair = (idx as TradingPair) + 1;
            let seed = config.seed.wrapping_add(idx as u64);
            let (producer, consumer) = spsc_ring::<LoggedCommand>(COMMAND_RING_CAPACITY);
            let sequencer = Sequencer::new(pair, producer);

            let (output_tx, output_rx) = output_ring(OUTPUT_RING_CAPACITY);
            let output = OutputFanout::new(vec![output_tx]);

            let wal = create_bench_wal(&config, idx)?;

            let stop = Arc::new(AtomicBool::new(false));
            let processed = Arc::new(AtomicU64::new(0));
            let stop_clone = Arc::clone(&stop);
            let processed_clone = Arc::clone(&processed);
            let record_flag_clone = Arc::clone(&record_flag);
            let record_epoch_clone = Arc::clone(&record_epoch);
            let stage_delays = config.stage_delays;
            let sample_every = config.sample_every.max(1);
            let pin_core = config.pin_core;

            let order_id_base = (pair as u64) << 32;
            let order_id_len = estimate_order_capacity(&config);

            let join = thread::spawn(move || {
                run_engine_thread(
                    pair,
                    consumer,
                    output,
                    wal,
                    stop_clone,
                    processed_clone,
                    record_flag_clone,
                    record_epoch_clone,
                    sample_every,
                    stage_delays,
                    pin_core,
                    idx,
                    order_id_base,
                    order_id_len,
                )
            });

            engine_handles.push(EngineHandle {
                stop,
                processed,
                join: Some(join),
            });

            pairs.push(PairState::new(pair, seed, sequencer, output_rx));
        }

        Ok(Self {
            config,
            accounts,
            pairs,
            engine_handles,
            record_flag,
            record_epoch,
        })
    }

    fn seed_books(&mut self) -> Result<(), String> {
        if self.config.book_depth == 0 {
            return Ok(());
        }

        let mut events_total = 0u64;
        let mut trades_total = 0u64;
        let mut max_live_orders = 0usize;
        let mut command_latencies = Vec::new();
        let processed_start = self.processed_total();
        let mut sent = 0u64;

        let pair_count = self.pairs.len();
        for pair_idx in 0..pair_count {
            let seed_sides = match self.config.scenario {
                Scenario::Baseline | Scenario::MultiPair => vec![Side::Buy],
                _ => vec![Side::Buy, Side::Sell],
            };

            for side in seed_sides {
                for level in 0..self.config.book_depth {
                    let price_offset = self.config.spread + level as u64;
                    let price = match side {
                        Side::Buy => self.config.mid_price.saturating_sub(price_offset).max(1),
                        Side::Sell => self.config.mid_price.saturating_add(price_offset),
                    };
                    let command = {
                        let pair = &mut self.pairs[pair_idx];
                        let qty = pair
                            .rng
                            .gen_range_inclusive_u64(self.config.qty_min, self.config.qty_max);
                        let account_id = pick_account_from(&self.accounts, &mut pair.rng);
                        let order_id = pair.next_order_id();
                        let command = build_new_order_command(
                            pair,
                            order_id,
                            account_id,
                            side,
                            price,
                            qty,
                        );
                        pair.pending_orders.insert(
                            order_id,
                            PendingOrder {
                                order_id,
                                account_id,
                                side,
                            },
                        );
                        pair.pending_orders_by_command
                            .insert(command.command_id, order_id);
                        command
                    };

                    loop {
                        let submit = {
                            let pair = &mut self.pairs[pair_idx];
                            pair.sequencer.submit(&command)
                        };
                        match submit {
                            Ok(_) => break,
                            Err(SequencerError::RingFull) => {
                                self.drain_outputs(
                                    &mut command_latencies,
                                    &mut events_total,
                                    &mut trades_total,
                                    &mut max_live_orders,
                                );
                                std::hint::spin_loop();
                            }
                            Err(err) => {
                                return Err(format!("sequencer error: {err:?}"));
                            }
                        }
                    }

                    sent += 1;
                }
            }
        }

        let target_processed = processed_start.saturating_add(sent);
        self.wait_for_processed(
            target_processed,
            &mut command_latencies,
            &mut events_total,
            &mut trades_total,
            &mut max_live_orders,
        );
        Ok(())
    }

    fn run_phase(&mut self, commands: u64, record: bool) -> Result<BenchReport, String> {
        let sample_every = self.config.sample_every.max(1);
        let sample_cap = if record {
            (commands / sample_every) as usize + 1
        } else {
            0
        };

        for pair in &mut self.pairs {
            pair.pending_commands.clear();
        }

        if record {
            self.record_epoch.fetch_add(1, Ordering::SeqCst);
        }
        self.record_flag.store(record, Ordering::SeqCst);

        let mut command_latencies = Vec::with_capacity(sample_cap);
        let mut events_total = 0u64;
        let mut trades_total = 0u64;
        let mut max_live_orders = 0usize;
        let mut max_queue_depth = 0usize;

        let mix = self.current_mix();

        let scenario = self.config.scenario;
        let duration_limit = self.config.duration;
        let stage_delays = self.config.stage_delays;
        let mid_price = self.config.mid_price;
        let spread = self.config.spread;
        let price_variance = self.config.price_variance;
        let qty_min = self.config.qty_min;
        let qty_max = self.config.qty_max;

        let processed_start = self.processed_total();
        let start_alloc = GLOBAL_ALLOC.snapshot();
        let start_telemetry = TelemetrySnapshot::read();
        let start = Instant::now();
        let pair_count = self.pairs.len().max(1);

        let mut processed = 0u64;
        let mut pair_idx = 0usize;
        while processed < commands {
            if let Some(duration) = duration_limit {
                if start.elapsed() >= duration {
                    break;
                }
            }

            self.drain_outputs(
                &mut command_latencies,
                &mut events_total,
                &mut trades_total,
                &mut max_live_orders,
            );

            let pair_slot = pair_idx % pair_count;
            pair_idx = pair_idx.wrapping_add(1);

            if self.config.queue_depth_limit > 0 {
                let depth = self.pairs[pair_slot].sequencer.queue_depth();
                max_queue_depth = max_queue_depth.max(depth);
                if depth >= self.config.queue_depth_limit {
                    std::hint::spin_loop();
                    continue;
                }
            }

            let action = {
                let pair = &mut self.pairs[pair_slot];
                choose_action(scenario, mix, &pair.live_orders, &mut pair.rng)
            };

            let (command, pending_order) = {
                let pair = &mut self.pairs[pair_slot];
                let mut pending_order = None;
                let command = match action {
                    Action::NewResting { side } => {
                        let order_id = pair.next_order_id();
                        let account_id = pick_account_from(&self.accounts, &mut pair.rng);
                        let price =
                            resting_price(mid_price, spread, price_variance, side, &mut pair.rng)
                                .max(1);
                        let qty = pair.rng.gen_range_inclusive_u64(qty_min, qty_max);
                        pending_order = Some(PendingOrder {
                            order_id,
                            account_id,
                            side,
                        });
                        build_new_order_command(pair, order_id, account_id, side, price, qty)
                    }
                    Action::NewAggressive { side } => {
                        let order_id = pair.next_order_id();
                        let account_id = pick_account_from(&self.accounts, &mut pair.rng);
                        let price = aggressive_price(
                            mid_price,
                            spread,
                            price_variance,
                            side,
                            &mut pair.rng,
                        )
                        .max(1);
                        let qty = pair.rng.gen_range_inclusive_u64(qty_min, qty_max);
                        pending_order = Some(PendingOrder {
                            order_id,
                            account_id,
                            side,
                        });
                        build_new_order_command(pair, order_id, account_id, side, price, qty)
                    }
                    Action::Cancel => {
                        let (order_id, meta) = match pair.live_orders.pick_any(&mut pair.rng) {
                            Some((order_id, meta)) => (order_id.clone(), meta.clone()),
                            None => {
                                continue;
                            }
                        };
                        build_cancel_command(pair, order_id, meta.account_id)
                    }
                    Action::Amend => {
                        let (order_id, meta) = match pair.live_orders.pick_any(&mut pair.rng) {
                            Some((order_id, meta)) => (order_id.clone(), meta.clone()),
                            None => {
                                continue;
                            }
                        };
                        let price_shift =
                            pair.rng.gen_range_inclusive_u64(1, price_variance.max(1));
                        let new_price = match meta.side {
                            Side::Buy => meta.price.saturating_add(price_shift),
                            Side::Sell => meta.price.saturating_sub(price_shift).max(1),
                        };
                        build_amend_command(pair, order_id, meta.account_id, new_price)
                    }
                };
                (command, pending_order)
            };

            let command_id = command.command_id;
            let sample = record && (processed + 1) % sample_every == 0;
            if sample {
                let pair = &mut self.pairs[pair_slot];
                pair.pending_commands.insert(
                    command_id,
                    PendingCommand {
                        started_at: Instant::now(),
                        sample: true,
                    },
                );
            }

            if let Some(pending) = pending_order {
                let pair = &mut self.pairs[pair_slot];
                let order_id = pending.order_id;
                pair.pending_orders.insert(order_id, pending);
                pair.pending_orders_by_command
                    .insert(command_id, order_id);
            }

            spin_for(stage_delays.ingress_us);
            spin_for(stage_delays.validation_us);
            spin_for(stage_delays.command_log_us);

            loop {
                let submit = {
                    let pair = &mut self.pairs[pair_slot];
                    pair.sequencer.submit(&command)
                };
                match submit {
                    Ok(_) => break,
                    Err(SequencerError::RingFull) => {
                        let depth = self.pairs[pair_slot].sequencer.queue_depth();
                        max_queue_depth = max_queue_depth.max(depth);
                        self.drain_outputs(
                            &mut command_latencies,
                            &mut events_total,
                            &mut trades_total,
                            &mut max_live_orders,
                        );
                        std::hint::spin_loop();
                    }
                    Err(err) => {
                        return Err(format!("sequencer error: {err:?}"));
                    }
                }
            }

            if processed & 0x3ff == 0 {
                let depth = self.pairs[pair_slot].sequencer.queue_depth();
                max_queue_depth = max_queue_depth.max(depth);
            }

            processed += 1;
        }

        let target_processed = processed_start.saturating_add(processed);
        self.wait_for_processed(
            target_processed,
            &mut command_latencies,
            &mut events_total,
            &mut trades_total,
            &mut max_live_orders,
        );

        for pair in &mut self.pairs {
            pair.pending_commands.clear();
        }

        let duration = start.elapsed();
        let end_alloc = GLOBAL_ALLOC.snapshot();
        let end_telemetry = TelemetrySnapshot::read();

        let mut matching_latencies = Vec::new();
        let mut dropped_events = 0u64;
        if record {
            let reports = self.stop_and_join_engines()?;
            let mut engine_events = 0u64;
            let mut engine_trades = 0u64;
            for report in reports {
                matching_latencies.extend(report.matching_latencies);
                engine_events = engine_events.saturating_add(report.events);
                engine_trades = engine_trades.saturating_add(report.trades);
                dropped_events = dropped_events.saturating_add(report.dropped_events);
            }
            events_total = engine_events;
            trades_total = engine_trades;
        }

        Ok(BenchReport {
            processed,
            events: events_total,
            trades: trades_total,
            duration,
            matching_latencies,
            command_latencies,
            max_live_orders,
            max_queue_depth,
            dropped_events,
            alloc_start: start_alloc,
            alloc_end: end_alloc,
            telemetry_start: start_telemetry,
            telemetry_end: end_telemetry,
        })
    }

    fn shutdown(&mut self) {
        let _ = self.stop_and_join_engines();
    }

    fn stop_and_join_engines(&mut self) -> Result<Vec<EngineThreadReport>, String> {
        for handle in &self.engine_handles {
            handle.stop.store(true, Ordering::Relaxed);
        }

        let mut reports = Vec::with_capacity(self.engine_handles.len());
        for handle in &mut self.engine_handles {
            if let Some(join) = handle.join.take() {
                let report = match join.join() {
                    Ok(result) => result.map_err(|err| format!("engine error: {err:?}"))?,
                    Err(_) => return Err("engine thread panicked".to_string()),
                };
                reports.push(report);
            }
        }
        Ok(reports)
    }

    fn processed_total(&self) -> u64 {
        self.engine_handles
            .iter()
            .map(|handle| handle.processed.load(Ordering::Relaxed))
            .sum()
    }

    fn outputs_empty(&self) -> bool {
        self.pairs.iter().all(|pair| pair.output_rx.len() == 0)
    }

    fn wait_for_processed(
        &mut self,
        target_processed: u64,
        command_latencies: &mut Vec<u64>,
        events_total: &mut u64,
        trades_total: &mut u64,
        max_live_orders: &mut usize,
    ) {
        loop {
            let drained = self.drain_outputs(
                command_latencies,
                events_total,
                trades_total,
                max_live_orders,
            );
            if self.processed_total() >= target_processed && self.outputs_empty() {
                break;
            }
            if drained == 0 {
                std::hint::spin_loop();
            }
        }
    }

    fn drain_outputs(
        &mut self,
        command_latencies: &mut Vec<u64>,
        events_total: &mut u64,
        trades_total: &mut u64,
        max_live_orders: &mut usize,
    ) -> usize {
        let mut drained = 0;
        for pair in &mut self.pairs {
            while let Some(event) = pair.output_rx.try_pop() {
                drained += 1;
                *events_total += 1;
                if matches!(event.kind, EventKind::TradeExecuted { .. }) {
                    *trades_total += 1;
                }
                apply_event(
                    &mut pair.live_orders,
                    &mut pair.pending_orders,
                    &mut pair.pending_orders_by_command,
                    &event,
                );
                if event.event_index == 0 {
                    if let Some(pending) = pair.pending_commands.remove(&event.command_id) {
                        if pending.sample {
                            command_latencies
                                .push(pending.started_at.elapsed().as_nanos() as u64);
                        }
                    }
                }
                *max_live_orders = (*max_live_orders).max(pair.live_orders.len());
            }
        }
        drained
    }

    fn current_mix(&self) -> MixWeights {
        match self.config.scenario {
            Scenario::Baseline => self.config.scenario_mix.baseline,
            Scenario::TradeHeavy => self.config.scenario_mix.trade_heavy,
            Scenario::Mixed | Scenario::MultiPair | Scenario::RecoveryWarmup => {
                self.config.scenario_mix.mixed
            }
        }
    }
}

fn pick_account_from(accounts: &[AccountId], rng: &mut Rng) -> AccountId {
    let idx = rng.gen_usize(accounts.len().max(1));
    accounts.get(idx).copied().unwrap_or(0)
}

fn choose_action(
    scenario: Scenario,
    mix: MixWeights,
    live_orders: &LiveOrders,
    rng: &mut Rng,
) -> Action {
    match scenario {
        Scenario::Baseline => {
            if live_orders.len() == 0 {
                return Action::NewResting { side: Side::Buy };
            }
            let total = mix.new_resting + mix.cancel;
            if total == 0 {
                return Action::NewResting { side: Side::Buy };
            }
            let pick = rng.gen_range_u64(0, total as u64) as u32;
            if pick < mix.cancel {
                Action::Cancel
            } else {
                Action::NewResting { side: Side::Buy }
            }
        }
        Scenario::TradeHeavy => {
            if live_orders.count_side(Side::Buy) == 0 {
                return Action::NewResting { side: Side::Buy };
            }
            if live_orders.count_side(Side::Sell) == 0 {
                return Action::NewResting { side: Side::Sell };
            }
            let total = mix.new_resting + mix.aggressive;
            if total == 0 {
                return Action::NewAggressive { side: Side::Buy };
            }
            let pick = rng.gen_range_u64(0, total as u64) as u32;
            let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
            if pick < mix.aggressive {
                Action::NewAggressive { side }
            } else {
                Action::NewResting { side }
            }
        }
        Scenario::Mixed | Scenario::RecoveryWarmup => {
            if live_orders.len() == 0 {
                let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
                return Action::NewResting { side };
            }
            let total = mix.total();
            if total == 0 {
                let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
                return Action::NewResting { side };
            }
            let pick = rng.gen_range_u64(0, total as u64) as u32;
            let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
            if pick < mix.aggressive {
                if live_orders.count_side(side.opposite()) == 0 {
                    Action::NewResting { side: side.opposite() }
                } else {
                    Action::NewAggressive { side }
                }
            } else if pick < mix.aggressive + mix.cancel {
                Action::Cancel
            } else if pick < mix.aggressive + mix.cancel + mix.amend {
                Action::Amend
            } else {
                Action::NewResting { side }
            }
        }
        Scenario::MultiPair => {
            if live_orders.len() == 0 {
                let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
                return Action::NewResting { side };
            }
            let total = mix.new_resting + mix.cancel;
            if total == 0 {
                let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
                return Action::NewResting { side };
            }
            let pick = rng.gen_range_u64(0, total as u64) as u32;
            if pick < mix.cancel {
                Action::Cancel
            } else {
                let side = if rng.gen_bool() { Side::Buy } else { Side::Sell };
                Action::NewResting { side }
            }
        }
    }
}

fn build_new_order_command(
    pair: &mut PairState,
    order_id: OrderId,
    account_id: AccountId,
    side: Side,
    price: Price,
    quantity: Quantity,
) -> Command {
    Command {
        command_id: pair.next_command_id(),
        account_id,
        trading_pair: pair.pair.clone(),
        timestamp: pair.next_timestamp(),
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
    }
}

fn build_cancel_command(
    pair: &mut PairState,
    order_id: OrderId,
    account_id: AccountId,
) -> Command {
    Command {
        command_id: pair.next_command_id(),
        account_id,
        trading_pair: pair.pair.clone(),
        timestamp: pair.next_timestamp(),
        risk_version: 1,
        config_version: 1,
        kind: CommandKind::CancelOrder(CancelOrder { order_id }),
    }
}

fn build_amend_command(
    pair: &mut PairState,
    order_id: OrderId,
    account_id: AccountId,
    new_price: Price,
) -> Command {
    Command {
        command_id: pair.next_command_id(),
        account_id,
        trading_pair: pair.pair.clone(),
        timestamp: pair.next_timestamp(),
        risk_version: 1,
        config_version: 1,
        kind: CommandKind::AmendOrder(AmendOrder {
            order_id,
            new_quantity: None,
            new_price: Some(new_price),
            new_time_in_force: None,
        }),
    }
}

fn apply_event(
    live_orders: &mut LiveOrders,
    pending_orders: &mut HashMap<OrderId, PendingOrder>,
    pending_orders_by_command: &mut HashMap<CommandId, OrderId>,
    event: &Event,
) {
    match &event.kind {
        EventKind::OrderResting {
            order_id,
            remaining_qty,
            price,
        } => {
            if let Some(pending) = pending_orders.remove(order_id) {
                live_orders.insert_or_update(
                    *order_id,
                    pending.account_id,
                    pending.side,
                    *price,
                    *remaining_qty,
                );
                pending_orders_by_command.remove(&event.command_id);
                return;
            }
            if let Some(existing) = live_orders.meta.get(order_id) {
                live_orders.insert_or_update(
                    *order_id,
                    existing.account_id,
                    existing.side,
                    *price,
                    *remaining_qty,
                );
            }
        }
        EventKind::OrderRejected { .. } => {
            if let Some(order_id) = pending_orders_by_command.remove(&event.command_id) {
                pending_orders.remove(&order_id);
            }
        }
        EventKind::OrderCancelled { order_id, .. } => {
            live_orders.remove(order_id);
        }
        EventKind::OrderFilled { order_id, .. } => {
            live_orders.remove(order_id);
            if pending_orders.remove(order_id).is_some() {
                pending_orders_by_command.remove(&event.command_id);
            }
        }
        EventKind::OrderExpired { order_id } => {
            live_orders.remove(order_id);
        }
        EventKind::OrderAmended {
            order_id,
            new_quantity,
            new_price,
        } => {
            live_orders.update_on_amend(order_id, *new_quantity, *new_price);
        }
        EventKind::TradeExecuted {
            maker_order_id,
            quantity,
            ..
        } => {
            live_orders.update_on_trade(maker_order_id, *quantity);
        }
        _ => {}
    }
}

fn resting_price(
    mid_price: Price,
    spread: Price,
    price_variance: Price,
    side: Side,
    rng: &mut Rng,
) -> Price {
    let variance = rng.gen_range_inclusive_u64(0, price_variance);
    let offset = spread.saturating_add(variance);
    match side {
        Side::Buy => mid_price.saturating_sub(offset).max(1),
        Side::Sell => mid_price.saturating_add(offset),
    }
}

fn aggressive_price(
    mid_price: Price,
    spread: Price,
    price_variance: Price,
    side: Side,
    rng: &mut Rng,
) -> Price {
    let variance = rng.gen_range_inclusive_u64(1, price_variance.max(1));
    let offset = spread.saturating_add(price_variance).saturating_add(variance);
    match side {
        Side::Buy => mid_price.saturating_add(offset),
        Side::Sell => mid_price.saturating_sub(offset).max(1),
    }
}

fn spin_for(microseconds: u64) {
    if microseconds == 0 {
        return;
    }
    let start = Instant::now();
    let target = Duration::from_micros(microseconds);
    while start.elapsed() < target {
        std::hint::spin_loop();
    }
}

enum BenchWal {
    Null,
    Memory { buffer: Vec<u8>, cap: usize },
    Durable(Wal),
}

impl WalSink for BenchWal {
    fn append_command_and_events(
        &mut self,
        logged: &LoggedCommand,
        events: &[Event],
    ) -> Result<(), WalError> {
        match self {
            BenchWal::Null => Ok(()),
            BenchWal::Durable(wal) => wal.append_command_and_events(logged, events),
            BenchWal::Memory { buffer, cap } => {
                if *cap == 0 {
                    return Ok(());
                }
                append_memory_record(buffer, *cap, 1, logged)?;
                for event in events {
                    append_memory_record(buffer, *cap, 2, event)?;
                }
                Ok(())
            }
        }
    }

    fn append_events_only(&mut self, events: &[Event]) -> Result<(), WalError> {
        match self {
            BenchWal::Null => Ok(()),
            BenchWal::Durable(wal) => wal.append_events_only(events),
            BenchWal::Memory { buffer, cap } => {
                if *cap == 0 {
                    return Ok(());
                }
                for event in events {
                    append_memory_record(buffer, *cap, 2, event)?;
                }
                Ok(())
            }
        }
    }

    fn append_snapshot_meta(&mut self, meta: &SnapshotMeta) -> Result<(), WalError> {
        match self {
            BenchWal::Null => Ok(()),
            BenchWal::Durable(wal) => wal.append_snapshot_meta(meta),
            BenchWal::Memory { buffer, cap } => {
                if *cap == 0 {
                    return Ok(());
                }
                append_memory_record(buffer, *cap, 3, meta)?;
                Ok(())
            }
        }
    }
}

fn create_bench_wal(config: &BenchConfig, pair_index: usize) -> Result<BenchWal, String> {
    match config.log_mode {
        LogMode::None => Ok(BenchWal::Null),
        LogMode::Memory => {
            if config.event_log_cap == 0 {
                Ok(BenchWal::Null)
            } else {
                let cap = config
                    .event_log_cap
                    .saturating_mul(MEMORY_RECORD_BYTES);
                Ok(BenchWal::Memory {
                    buffer: Vec::new(),
                    cap,
                })
            }
        }
        LogMode::Durable => {
            let capacity = wal_capacity_bytes(config);
            let path = wal_path_for_pair(&config.durable_path, pair_index, config.pairs);
            let wal = Wal::create(WalConfig {
                path: path.into(),
                capacity_bytes: capacity,
                fsync: config.fsync,
            })
            .map_err(|err| err.message)?;
            Ok(BenchWal::Durable(wal))
        }
    }
}

fn wal_capacity_bytes(config: &BenchConfig) -> usize {
    let seed_per_pair = match config.scenario {
        Scenario::Baseline | Scenario::MultiPair => config.book_depth,
        _ => config.book_depth.saturating_mul(2),
    } as u64;
    let total_commands = config
        .commands
        .saturating_add(config.warmup_commands)
        .saturating_add(seed_per_pair.saturating_mul(config.pairs as u64));
    let per_pair = (total_commands / config.pairs.max(1) as u64).max(1);
    let estimate = (per_pair as usize).saturating_mul(WAL_BYTES_PER_COMMAND);
    estimate.max(MIN_WAL_CAPACITY_BYTES)
}

fn estimate_order_capacity(config: &BenchConfig) -> usize {
    let seed_sides = match config.scenario {
        Scenario::Baseline | Scenario::MultiPair => 1,
        _ => 2,
    };
    let seed_orders = config.book_depth.saturating_mul(seed_sides);
    let commands = config
        .commands
        .saturating_add(config.warmup_commands)
        .saturating_add(1024);
    let total = seed_orders.saturating_add(commands as usize);
    total.max(1024)
}

fn wal_path_for_pair(base: &str, pair_index: usize, total_pairs: usize) -> String {
    if total_pairs <= 1 {
        base.to_string()
    } else {
        format!("{base}.pair{}", pair_index + 1)
    }
}

fn append_memory_record<T: Serialize>(
    buffer: &mut Vec<u8>,
    cap: usize,
    record_type: u8,
    value: &T,
) -> Result<(), WalError> {
    let bytes = bincode::serialize(value).map_err(|err| WalError {
        message: err.to_string(),
    })?;
    append_memory_bytes(buffer, cap, record_type, &bytes)
}

fn append_memory_bytes(
    buffer: &mut Vec<u8>,
    cap: usize,
    record_type: u8,
    payload: &[u8],
) -> Result<(), WalError> {
    let record_size = 1usize.saturating_add(4).saturating_add(payload.len());
    if record_size > cap {
        return Err(WalError {
            message: "memory WAL record exceeds cap".to_string(),
        });
    }
    if buffer.len().saturating_add(record_size) > cap {
        buffer.clear();
    }
    buffer.push(record_type);
    buffer.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    buffer.extend_from_slice(payload);
    Ok(())
}

fn run_engine_thread(
    trading_pair: TradingPair,
    input: SpscConsumer<LoggedCommand>,
    output: OutputFanout,
    mut wal: BenchWal,
    stop: Arc<AtomicBool>,
    processed: Arc<AtomicU64>,
    record_flag: Arc<AtomicBool>,
    record_epoch: Arc<AtomicU64>,
    sample_every: u64,
    stage_delays: StageDelays,
    pin_core: Option<usize>,
    pair_index: usize,
    order_id_base: OrderId,
    order_id_len: usize,
) -> Result<EngineThreadReport, EngineError> {
    if let Some(core) = pin_core {
        if let Err(err) = pin_to_core(core + pair_index) {
            eprintln!(
                "cpu pinning skipped for pair {}: {}",
                pair_index + 1,
                err
            );
        }
    }

    let mut engine = MatchingEngine::with_order_id_range(trading_pair, 1, order_id_base, order_id_len);
    let mut matching_latencies = Vec::new();
    let mut events_total = 0u64;
    let mut trades_total = 0u64;
    let mut dropped_events = 0u64;
    let mut local_processed = 0u64;
    let mut sample_counter = 0u64;
    let mut local_epoch = record_epoch.load(Ordering::Relaxed);

    loop {
        if let Some(logged) = input.try_pop() {
            let epoch_now = record_epoch.load(Ordering::Relaxed);
            if epoch_now != local_epoch {
                matching_latencies.clear();
                sample_counter = 0;
                local_epoch = epoch_now;
            }

            let logged_for_wal = logged.clone();
            let start = Instant::now();
            let events = engine.apply(logged)?;
            let match_nanos = start.elapsed().as_nanos() as u64;
            if let Err(err) = wal.append_command_and_events(&logged_for_wal, &events) {
                return Err(EngineError::WalAppendFailed { reason: err.message });
            }

            if record_flag.load(Ordering::Relaxed) {
                sample_counter = sample_counter.saturating_add(1);
                if sample_every == 1 || sample_counter % sample_every == 0 {
                    matching_latencies.push(match_nanos);
                }
            }

            spin_for(stage_delays.event_log_us);
            let dropped = output.publish(&events) as u64;
            spin_for(stage_delays.publish_us);

            events_total = events_total.saturating_add(events.len() as u64);
            trades_total = trades_total.saturating_add(
                events
                    .iter()
                    .filter(|event| matches!(event.kind, EventKind::TradeExecuted { .. }))
                    .count() as u64,
            );
            dropped_events = dropped_events.saturating_add(dropped);

            local_processed = local_processed.saturating_add(1);
            if local_processed & 0x3ff == 0 {
                processed.store(local_processed, Ordering::Relaxed);
            }
        } else {
            if processed.load(Ordering::Relaxed) != local_processed {
                processed.store(local_processed, Ordering::Relaxed);
            }
            if stop.load(Ordering::Relaxed) && input.len() == 0 {
                break;
            }
            std::hint::spin_loop();
        }
    }

    processed.store(local_processed, Ordering::Relaxed);

    Ok(EngineThreadReport {
        matching_latencies,
        events: events_total,
        trades: trades_total,
        dropped_events,
    })
}

struct TelemetrySnapshot {
    cpu_user_ticks: u64,
    cpu_system_ticks: u64,
    voluntary_ctxt_switches: u64,
    involuntary_ctxt_switches: u64,
    vm_rss_kb: u64,
    vm_hwm_kb: u64,
}

impl TelemetrySnapshot {
    fn read() -> Option<Self> {
        #[cfg(target_os = "linux")]
        {
            let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
            let status = std::fs::read_to_string("/proc/self/status").ok()?;
            let (cpu_user_ticks, cpu_system_ticks) = parse_proc_stat(&stat)?;
            let (voluntary, involuntary, vm_rss_kb, vm_hwm_kb) = parse_proc_status(&status)?;
            Some(Self {
                cpu_user_ticks,
                cpu_system_ticks,
                voluntary_ctxt_switches: voluntary,
                involuntary_ctxt_switches: involuntary,
                vm_rss_kb,
                vm_hwm_kb,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            None
        }
    }
}

#[cfg(target_os = "linux")]
fn parse_proc_stat(contents: &str) -> Option<(u64, u64)> {
    let end = contents.rfind(')')?;
    let rest = contents.get(end + 1..)?;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    if fields.len() < 13 {
        return None;
    }
    let utime = fields.get(11)?.parse::<u64>().ok()?;
    let stime = fields.get(12)?.parse::<u64>().ok()?;
    Some((utime, stime))
}

#[cfg(target_os = "linux")]
fn parse_proc_status(contents: &str) -> Option<(u64, u64, u64, u64)> {
    let mut voluntary = None;
    let mut involuntary = None;
    let mut vm_rss_kb = None;
    let mut vm_hwm_kb = None;

    for line in contents.lines() {
        if let Some(value) = line.strip_prefix("voluntary_ctxt_switches:") {
            voluntary = value.trim().parse::<u64>().ok();
        } else if let Some(value) = line.strip_prefix("nonvoluntary_ctxt_switches:") {
            involuntary = value.trim().parse::<u64>().ok();
        } else if let Some(value) = line.strip_prefix("VmRSS:") {
            vm_rss_kb = value.trim().split_whitespace().next()?.parse::<u64>().ok();
        } else if let Some(value) = line.strip_prefix("VmHWM:") {
            vm_hwm_kb = value.trim().split_whitespace().next()?.parse::<u64>().ok();
        }
    }

    Some((
        voluntary.unwrap_or(0),
        involuntary.unwrap_or(0),
        vm_rss_kb.unwrap_or(0),
        vm_hwm_kb.unwrap_or(0),
    ))
}

fn render_report(config: &BenchConfig, mut report: BenchReport) -> i32 {
    report.matching_latencies.sort_unstable();
    let matching_stats = percentile_report(&report.matching_latencies);

    report.command_latencies.sort_unstable();
    let command_stats = percentile_report(&report.command_latencies);

    let elapsed = report.duration.as_secs_f64().max(0.000_001);
    let ops_per_sec = report.processed as f64 / elapsed;
    let trades_per_sec = report.trades as f64 / elapsed;

    println!("Scenario: {}", config.scenario.as_str());
    println!("Pairs: {}", config.pairs);
    println!("Commands: {}", report.processed);
    println!("Warmup Commands: {}", config.warmup_commands);
    println!("Duration: {:.3}s", elapsed);
    println!("Log Mode: {}", config.log_mode.as_str());
    println!("WAL Cap: {}", config.event_log_cap);
    println!("Sample Every: {}", config.sample_every);
    println!("Max Live Orders: {}", report.max_live_orders);
    println!("Queue Depth Max: {}", report.max_queue_depth);
    println!("Queue Depth Limit: {}", config.queue_depth_limit);
    println!("Events: {}", report.events);
    println!("Trades: {}", report.trades);
    println!("Dropped Events: {}", report.dropped_events);
    println!("Throughput Ops/sec: {:.2}", ops_per_sec);
    println!("Trades/sec: {:.2}", trades_per_sec);
    println!(
        "Matching Latency (us): p50={:.3} p90={:.3} p95={:.3} p99={:.3} p99.9={:.3}",
        nanos_to_micros(matching_stats.p50),
        nanos_to_micros(matching_stats.p90),
        nanos_to_micros(matching_stats.p95),
        nanos_to_micros(matching_stats.p99),
        nanos_to_micros(matching_stats.p999)
    );
    println!(
        "Command Latency (us): p50={:.3} p90={:.3} p95={:.3} p99={:.3} p99.9={:.3}",
        nanos_to_micros(command_stats.p50),
        nanos_to_micros(command_stats.p90),
        nanos_to_micros(command_stats.p95),
        nanos_to_micros(command_stats.p99),
        nanos_to_micros(command_stats.p999)
    );
    println!(
        "Stage Delays (us): ingress={} validation={} command_log={} event_log={} publish={}",
        config.stage_delays.ingress_us,
        config.stage_delays.validation_us,
        config.stage_delays.command_log_us,
        config.stage_delays.event_log_us,
        config.stage_delays.publish_us
    );

    render_telemetry(&report);
    println!("GC Pauses: n/a");
    render_allocations(&report);

    if config.gate {
        let mut failures = Vec::new();
        let max_p99 = config.p99_target_us as f64 * (1.0 + config.gate_slack_pct / 100.0);
        let p99_us = nanos_to_micros(matching_stats.p99);
        if p99_us > max_p99 {
            failures.push(format!(
                "p99 matching {:.3}us exceeds {:.3}us",
                p99_us, max_p99
            ));
        }
        if ops_per_sec < config.throughput_target {
            failures.push(format!(
                "throughput {:.2} ops/sec below target {:.2}",
                ops_per_sec, config.throughput_target
            ));
        }
        if failures.is_empty() {
            println!("Gate: PASS");
            0
        } else {
            println!("Gate: FAIL");
            for failure in failures {
                println!(" - {failure}");
            }
            1
        }
    } else {
        println!("Gate: SKIPPED");
        0
    }
}

struct Percentiles {
    p50: u64,
    p90: u64,
    p95: u64,
    p99: u64,
    p999: u64,
}

fn percentile_report(samples: &[u64]) -> Percentiles {
    if samples.is_empty() {
        return Percentiles {
            p50: 0,
            p90: 0,
            p95: 0,
            p99: 0,
            p999: 0,
        };
    }
    Percentiles {
        p50: percentile(samples, 50.0),
        p90: percentile(samples, 90.0),
        p95: percentile(samples, 95.0),
        p99: percentile(samples, 99.0),
        p999: percentile(samples, 99.9),
    }
}

fn percentile(samples: &[u64], percentile: f64) -> u64 {
    if samples.is_empty() {
        return 0;
    }
    let rank = ((percentile / 100.0) * samples.len() as f64).ceil() as usize;
    let idx = rank.saturating_sub(1).min(samples.len().saturating_sub(1));
    samples[idx]
}

fn nanos_to_micros(value: u64) -> f64 {
    value as f64 / 1_000.0
}

fn render_telemetry(report: &BenchReport) {
    if let (Some(start), Some(end)) = (&report.telemetry_start, &report.telemetry_end) {
        let ticks = (end.cpu_user_ticks + end.cpu_system_ticks)
            .saturating_sub(start.cpu_user_ticks + start.cpu_system_ticks);
        let elapsed = report.duration.as_secs_f64().max(0.000_001);
        let cpu_util = ticks_per_second()
            .map(|tps| (ticks as f64 / tps) / elapsed * 100.0)
            .unwrap_or(0.0);
        let voluntary = end
            .voluntary_ctxt_switches
            .saturating_sub(start.voluntary_ctxt_switches);
        let involuntary = end
            .involuntary_ctxt_switches
            .saturating_sub(start.involuntary_ctxt_switches);
        println!(
            "Telemetry: cpu_util={:.2}% ctx_voluntary={} ctx_involuntary={} rss_kb={} hwm_kb={}",
            cpu_util, voluntary, involuntary, end.vm_rss_kb, end.vm_hwm_kb
        );
    } else {
        println!("Telemetry: unavailable");
    }
}

fn render_allocations(report: &BenchReport) {
    let allocated = report
        .alloc_end
        .allocated
        .saturating_sub(report.alloc_start.allocated);
    let deallocated = report
        .alloc_end
        .deallocated
        .saturating_sub(report.alloc_start.deallocated);
    let allocations = report
        .alloc_end
        .allocations
        .saturating_sub(report.alloc_start.allocations);
    let deallocations = report
        .alloc_end
        .deallocations
        .saturating_sub(report.alloc_start.deallocations);
    let elapsed = report.duration.as_secs_f64().max(0.000_001);
    let alloc_rate = allocated as f64 / elapsed;
    println!(
        "Allocations: bytes={} deallocated_bytes={} allocs={} deallocs={} alloc_rate={:.2} B/s",
        allocated, deallocated, allocations, deallocations, alloc_rate
    );
}

#[cfg(target_os = "linux")]
fn ticks_per_second() -> Option<f64> {
    let tps = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if tps <= 0 {
        None
    } else {
        Some(tps as f64)
    }
}

#[cfg(not(target_os = "linux"))]
fn ticks_per_second() -> Option<f64> {
    None
}

fn print_usage() {
    println!(
        "Usage: latency_bench [options]\n\
         \n\
         Options:\n\
         --scenario <baseline|trade-heavy|mixed|multi-pair|recovery-warmup>\n\
         --pairs <n>\n\
         --commands <n>\n\
         --warmup-commands <n>\n\
         --duration-secs <n>\n\
         --seed <n>\n\
         --book-depth <n>\n\
         --log-mode <none|memory|durable>\n\
         --event-log-cap <n> (memory WAL cap records)\n\
         --durable-path <path>\n\
         --fsync\n\
         --sample-every <n>\n\
         --queue-depth-limit <n>\n\
         --gate | --no-gate\n\
         --p99-target-us <n>\n\
         --throughput-target <n>\n\
         --gate-slack-pct <n>\n\
         --mix <new=..,aggressive=..,cancel=..,amend=..>\n\
         --pin-core <n>\n\
         --price-mid <n>\n\
         --price-spread <n>\n\
         --price-variance <n>\n\
         --qty-min <n>\n\
         --qty-max <n>\n\
         --accounts <n>\n\
         --simulate-ingress-us <n>\n\
         --simulate-validation-us <n>\n\
         --simulate-command-log-us <n>\n\
         --simulate-event-log-us <n>\n\
         --simulate-publish-us <n>\n\
         --help\n"
    );
}

fn parse_args() -> Result<BenchConfig, String> {
    let mut config = BenchConfig::default();
    let mut args = std::env::args().skip(1).peekable();

    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            print_usage();
            std::process::exit(0);
        }
        if !arg.starts_with("--") {
            return Err(format!("unexpected argument: {arg}"));
        }
        let (key, inline_value) = split_arg(&arg);
        let value = inline_value.map(|value| value.to_string());

        match key {
            "scenario" => {
                let value = take_value(&mut args, value, "scenario")?;
                config.scenario = Scenario::from_str(&value)
                    .ok_or_else(|| format!("invalid scenario: {value}"))?;
            }
            "pairs" => {
                config.pairs = take_value(&mut args, value, "pairs")?.parse().map_err(|err| {
                    format!("invalid pairs value: {err}")
                })?;
            }
            "commands" => {
                config.commands =
                    take_value(&mut args, value, "commands")?.parse().map_err(|err| {
                        format!("invalid commands value: {err}")
                    })?;
            }
            "warmup-commands" => {
                config.warmup_commands =
                    take_value(&mut args, value, "warmup-commands")?
                        .parse()
                        .map_err(|err| format!("invalid warmup-commands value: {err}"))?;
            }
            "duration-secs" => {
                let secs: u64 =
                    take_value(&mut args, value, "duration-secs")?.parse().map_err(|err| {
                        format!("invalid duration-secs value: {err}")
                    })?;
                config.duration = Some(Duration::from_secs(secs));
            }
            "seed" => {
                config.seed = take_value(&mut args, value, "seed")?.parse().map_err(|err| {
                    format!("invalid seed value: {err}")
                })?;
            }
            "book-depth" => {
                config.book_depth =
                    take_value(&mut args, value, "book-depth")?.parse().map_err(|err| {
                        format!("invalid book-depth value: {err}")
                    })?;
            }
            "log-mode" => {
                let value = take_value(&mut args, value, "log-mode")?;
                config.log_mode =
                    LogMode::from_str(&value).ok_or_else(|| format!("invalid log-mode: {value}"))?;
            }
            "event-log-cap" => {
                config.event_log_cap =
                    take_value(&mut args, value, "event-log-cap")?
                        .parse()
                        .map_err(|err| format!("invalid event-log-cap value: {err}"))?;
            }
            "durable-path" => {
                config.durable_path =
                    take_value(&mut args, value, "durable-path")?.to_string();
            }
            "fsync" => {
                config.fsync = true;
            }
            "sample-every" => {
                config.sample_every =
                    take_value(&mut args, value, "sample-every")?.parse().map_err(|err| {
                        format!("invalid sample-every value: {err}")
                    })?;
            }
            "queue-depth-limit" => {
                config.queue_depth_limit =
                    take_value(&mut args, value, "queue-depth-limit")?
                        .parse()
                        .map_err(|err| format!("invalid queue-depth-limit value: {err}"))?;
            }
            "gate" => {
                config.gate = true;
            }
            "no-gate" => {
                config.gate = false;
            }
            "p99-target-us" => {
                config.p99_target_us =
                    take_value(&mut args, value, "p99-target-us")?.parse().map_err(|err| {
                        format!("invalid p99-target-us value: {err}")
                    })?;
            }
            "throughput-target" => {
                config.throughput_target =
                    take_value(&mut args, value, "throughput-target")?
                        .parse()
                        .map_err(|err| format!("invalid throughput-target value: {err}"))?;
            }
            "gate-slack-pct" => {
                config.gate_slack_pct =
                    take_value(&mut args, value, "gate-slack-pct")?.parse().map_err(|err| {
                        format!("invalid gate-slack-pct value: {err}")
                    })?;
            }
            "mix" => {
                let value = take_value(&mut args, value, "mix")?;
                config.mix_override = Some(parse_mix(&value)?);
            }
            "pin-core" => {
                config.pin_core =
                    Some(take_value(&mut args, value, "pin-core")?.parse().map_err(
                        |err| format!("invalid pin-core value: {err}"),
                    )?);
            }
            "price-mid" => {
                config.mid_price =
                    take_value(&mut args, value, "price-mid")?.parse().map_err(|err| {
                        format!("invalid price-mid value: {err}")
                    })?;
            }
            "price-spread" => {
                config.spread =
                    take_value(&mut args, value, "price-spread")?.parse().map_err(|err| {
                        format!("invalid price-spread value: {err}")
                    })?;
            }
            "price-variance" => {
                config.price_variance =
                    take_value(&mut args, value, "price-variance")?.parse().map_err(|err| {
                        format!("invalid price-variance value: {err}")
                    })?;
            }
            "qty-min" => {
                config.qty_min =
                    take_value(&mut args, value, "qty-min")?.parse().map_err(|err| {
                        format!("invalid qty-min value: {err}")
                    })?;
            }
            "qty-max" => {
                config.qty_max =
                    take_value(&mut args, value, "qty-max")?.parse().map_err(|err| {
                        format!("invalid qty-max value: {err}")
                    })?;
            }
            "accounts" => {
                config.accounts =
                    take_value(&mut args, value, "accounts")?.parse().map_err(|err| {
                        format!("invalid accounts value: {err}")
                    })?;
            }
            "simulate-ingress-us" => {
                config.stage_delays.ingress_us =
                    take_value(&mut args, value, "simulate-ingress-us")?
                        .parse()
                        .map_err(|err| format!("invalid simulate-ingress-us value: {err}"))?;
            }
            "simulate-validation-us" => {
                config.stage_delays.validation_us =
                    take_value(&mut args, value, "simulate-validation-us")?
                        .parse()
                        .map_err(|err| format!("invalid simulate-validation-us value: {err}"))?;
            }
            "simulate-command-log-us" => {
                config.stage_delays.command_log_us =
                    take_value(&mut args, value, "simulate-command-log-us")?
                        .parse()
                        .map_err(|err| {
                            format!("invalid simulate-command-log-us value: {err}")
                        })?;
            }
            "simulate-event-log-us" => {
                config.stage_delays.event_log_us =
                    take_value(&mut args, value, "simulate-event-log-us")?
                        .parse()
                        .map_err(|err| format!("invalid simulate-event-log-us value: {err}"))?;
            }
            "simulate-publish-us" => {
                config.stage_delays.publish_us =
                    take_value(&mut args, value, "simulate-publish-us")?
                        .parse()
                        .map_err(|err| format!("invalid simulate-publish-us value: {err}"))?;
            }
            _ => {
                return Err(format!("unknown option: {key}"));
            }
        }
    }

    if config.qty_min == 0 || config.qty_max == 0 {
        return Err("qty-min and qty-max must be >= 1".to_string());
    }
    if config.qty_min > config.qty_max {
        return Err("qty-min cannot be greater than qty-max".to_string());
    }
    if config.sample_every == 0 {
        return Err("sample-every must be >= 1".to_string());
    }
    if config.queue_depth_limit > COMMAND_RING_CAPACITY {
        return Err("queue-depth-limit cannot exceed ring capacity".to_string());
    }
    if config.pairs == 0 {
        return Err("pairs must be >= 1".to_string());
    }

    Ok(config)
}

fn split_arg(arg: &str) -> (&str, Option<&str>) {
    if let Some(idx) = arg.find('=') {
        (&arg[2..idx], Some(&arg[idx + 1..]))
    } else {
        (&arg[2..], None)
    }
}

fn take_value<I>(
    args: &mut std::iter::Peekable<I>,
    inline: Option<String>,
    name: &str,
) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    if let Some(value) = inline {
        return Ok(value);
    }
    match args.next() {
        Some(value) if !value.starts_with("--") => Ok(value),
        _ => Err(format!("missing value for --{name}")),
    }
}

fn parse_mix(value: &str) -> Result<MixWeights, String> {
    let mut mix = MixWeights {
        new_resting: 0,
        aggressive: 0,
        cancel: 0,
        amend: 0,
    };
    for part in value.split(',') {
        let mut iter = part.split('=');
        let key = iter.next().unwrap_or("").trim();
        let val = iter
            .next()
            .ok_or_else(|| format!("invalid mix segment: {part}"))?
            .trim()
            .parse::<u32>()
            .map_err(|err| format!("invalid mix value: {err}"))?;
        match key {
            "new" => mix.new_resting = val,
            "aggressive" => mix.aggressive = val,
            "cancel" => mix.cancel = val,
            "amend" => mix.amend = val,
            _ => return Err(format!("invalid mix key: {key}")),
        }
    }
    if mix.total() == 0 {
        return Err("mix weights must sum to > 0".to_string());
    }
    Ok(mix)
}

#[cfg(target_os = "linux")]
fn pin_to_core(core: usize) -> Result<(), String> {
    let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    unsafe {
        libc::CPU_ZERO(&mut set);
        libc::CPU_SET(core, &mut set);
        let res = libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
        if res != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn pin_to_core(_core: usize) -> Result<(), String> {
    Err("cpu pinning not supported".to_string())
}
