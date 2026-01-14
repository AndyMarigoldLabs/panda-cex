use crate::engine::{EngineError, MatchingEngine};
use crate::log::LoggedCommand;
use crate::output::OutputFanout;
use crate::snapshot::SnapshotStore;
use crate::spsc::SpscConsumer;
use crate::types::{CommandKind, SystemControl};
use crate::wal::WalSink;

pub struct EnginePipeline<W: WalSink> {
    engine: MatchingEngine,
    input: SpscConsumer<LoggedCommand>,
    wal: W,
    output: OutputFanout,
    dropped_events: u64,
    snapshot_store: Option<SnapshotStore>,
}

impl<W: WalSink> EnginePipeline<W> {
    pub fn new(
        engine: MatchingEngine,
        input: SpscConsumer<LoggedCommand>,
        wal: W,
        output: OutputFanout,
    ) -> Self {
        Self {
            engine,
            input,
            wal,
            output,
            dropped_events: 0,
            snapshot_store: None,
        }
    }

    pub fn with_snapshot_store(mut self, snapshot_store: SnapshotStore) -> Self {
        self.snapshot_store = Some(snapshot_store);
        self
    }

    pub fn set_snapshot_store(&mut self, snapshot_store: SnapshotStore) {
        self.snapshot_store = Some(snapshot_store);
    }

    pub fn step(&mut self) -> Result<usize, EngineError> {
        let logged = match self.input.try_pop() {
            Some(logged) => logged,
            None => return Ok(0),
        };
        let snapshot_requested = matches!(
            logged.command.kind,
            CommandKind::SystemControl(SystemControl::Snapshot)
        );
        let snapshot_id = logged.command_seq;
        let events = self.engine.apply_with_wal(logged, &mut self.wal)?;
        if snapshot_requested {
            if let Some(store) = &self.snapshot_store {
                let snapshot = self
                    .engine
                    .snapshot_state(snapshot_id)
                    .map_err(|err| EngineError::SnapshotFailed { reason: err.message })?;
                store
                    .write_snapshot(&snapshot)
                    .map_err(|err| EngineError::SnapshotFailed { reason: err.message })?;
                self.wal
                    .append_snapshot_meta(snapshot.meta())
                    .map_err(|err| EngineError::SnapshotFailed { reason: err.message })?;
            }
        }
        let dropped = self.output.publish(&events) as u64;
        self.dropped_events = self.dropped_events.saturating_add(dropped);
        Ok(events.len())
    }

    pub fn dropped_events(&self) -> u64 {
        self.dropped_events
    }

    pub fn engine(&self) -> &MatchingEngine {
        &self.engine
    }

    pub fn engine_mut(&mut self) -> &mut MatchingEngine {
        &mut self.engine
    }
}
