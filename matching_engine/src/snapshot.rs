use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use memmap2::MmapMut;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use crate::order_book::OrderBookSnapshot;
use crate::types::{EngineStatus, Timestamp, TradingPair, Version};

const SNAPSHOT_MAGIC: [u8; 4] = *b"SNP1";
const SNAPSHOT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
pub struct SnapshotMeta {
    pub snapshot_id: u64,
    pub trading_pair: TradingPair,
    pub config_version: Version,
    pub status: EngineStatus,
    pub last_command_seq: u64,
    pub last_event_seq: u64,
    pub last_trade_seq: u64,
    pub engine_time: Timestamp,
    pub book_checksum: u64,
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
pub struct EngineSnapshot {
    magic: [u8; 4],
    version: u32,
    meta: SnapshotMeta,
    order_book: OrderBookSnapshot,
}

impl EngineSnapshot {
    pub fn new(meta: SnapshotMeta, order_book: OrderBookSnapshot) -> Self {
        Self {
            magic: SNAPSHOT_MAGIC,
            version: SNAPSHOT_VERSION,
            meta,
            order_book,
        }
    }

    pub fn meta(&self) -> &SnapshotMeta {
        &self.meta
    }

    pub fn order_book(&self) -> &OrderBookSnapshot {
        &self.order_book
    }

    pub fn into_parts(self) -> (SnapshotMeta, OrderBookSnapshot) {
        (self.meta, self.order_book)
    }

    pub fn validate(&self) -> Result<(), SnapshotError> {
        if self.magic != SNAPSHOT_MAGIC {
            return Err(SnapshotError::new("snapshot magic mismatch"));
        }
        if self.version != SNAPSHOT_VERSION {
            return Err(SnapshotError::new("snapshot version mismatch"));
        }
        let checksum = compute_book_checksum(&self.order_book)?;
        if checksum != self.meta.book_checksum {
            return Err(SnapshotError::new("snapshot checksum mismatch"));
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct SnapshotError {
    pub message: String,
}

impl SnapshotError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<std::io::Error> for SnapshotError {
    fn from(err: std::io::Error) -> Self {
        Self::new(err.to_string())
    }
}

fn rkyv_error(err: impl std::fmt::Display) -> SnapshotError {
    SnapshotError::new(err.to_string())
}

pub struct SnapshotStore {
    base_dir: PathBuf,
}

impl SnapshotStore {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    pub fn snapshot_path(&self, trading_pair: TradingPair, snapshot_id: u64) -> PathBuf {
        self.base_dir
            .join(format!("snapshot_pair{}_{}.bin", trading_pair, snapshot_id))
    }

    pub fn write_snapshot(&self, snapshot: &EngineSnapshot) -> Result<PathBuf, SnapshotError> {
        fs::create_dir_all(&self.base_dir)?;
        let meta = snapshot.meta();
        let final_path = self.snapshot_path(meta.trading_pair, meta.snapshot_id);
        let temp_path = final_path.with_extension("tmp");

        let bytes = rkyv::to_bytes::<_, 1024>(snapshot).map_err(rkyv_error)?;

        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&temp_path)?;
        file.set_len(bytes.len() as u64)?;
        let mut mmap = unsafe { MmapMut::map_mut(&file)? };
        mmap[..bytes.len()].copy_from_slice(&bytes);
        mmap.flush()?;
        file.sync_all()?;

        fs::rename(&temp_path, &final_path)?;
        Ok(final_path)
    }
}

pub fn read_snapshot(path: impl AsRef<Path>) -> Result<EngineSnapshot, SnapshotError> {
    let bytes = fs::read(path)?;
    let snapshot: EngineSnapshot = rkyv::from_bytes(&bytes).map_err(rkyv_error)?;
    snapshot.validate()?;
    Ok(snapshot)
}

pub fn compute_book_checksum(snapshot: &OrderBookSnapshot) -> Result<u64, SnapshotError> {
    let bytes = rkyv::to_bytes::<_, 1024>(snapshot).map_err(rkyv_error)?;
    Ok(xxh3_64(&bytes))
}
