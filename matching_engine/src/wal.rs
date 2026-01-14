use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use memmap2::{Mmap, MmapMut};
use serde::{Deserialize, Serialize};

use crate::log::LoggedCommand;
use crate::snapshot::SnapshotMeta;
use crate::types::Event;

const WAL_MAGIC: [u8; 4] = *b"WAL1";
const WAL_VERSION: u8 = 1;
const WAL_HEADER_LEN: usize = 16;
const RECORD_HEADER_LEN: usize = 8;

#[derive(Debug, Clone)]
pub struct WalConfig {
    pub path: PathBuf,
    pub capacity_bytes: usize,
    pub fsync: bool,
}

#[derive(Debug, Clone)]
pub enum WalRecord {
    Command(LoggedCommand),
    Event(Event),
    SnapshotMeta(SnapshotMeta),
}

#[derive(Debug, Clone)]
pub struct WalError {
    pub message: String,
}

pub trait WalSink {
    fn append_command_and_events(
        &mut self,
        logged: &LoggedCommand,
        events: &[Event],
    ) -> Result<(), WalError>;
    fn append_events_only(&mut self, events: &[Event]) -> Result<(), WalError>;
    fn append_snapshot_meta(&mut self, meta: &SnapshotMeta) -> Result<(), WalError>;
}

#[derive(Debug)]
pub struct Wal {
    file: File,
    mmap: MmapMut,
    write_pos: usize,
    fsync: bool,
}

impl Wal {
    pub fn create(config: WalConfig) -> Result<Self, WalError> {
        if config.capacity_bytes < WAL_HEADER_LEN + RECORD_HEADER_LEN {
            return Err(WalError {
                message: "wal capacity too small".to_string(),
            });
        }

        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(true)
            .open(&config.path)
            .map_err(|err| WalError {
                message: err.to_string(),
            })?;

        file.set_len(config.capacity_bytes as u64)
            .map_err(|err| WalError {
                message: err.to_string(),
            })?;

        let mut mmap = unsafe { MmapMut::map_mut(&file) }.map_err(|err| WalError {
            message: err.to_string(),
        })?;

        write_header(&mut mmap, WAL_HEADER_LEN as u64)?;
        Ok(Self {
            file,
            mmap,
            write_pos: WAL_HEADER_LEN,
            fsync: config.fsync,
        })
    }

    pub fn append_record(&mut self, record: WalRecord) -> Result<(), WalError> {
        match record {
            WalRecord::Command(logged) => self.append_command_and_events(&logged, &[]),
            WalRecord::Event(event) => self.append_events_only(std::slice::from_ref(&event)),
            WalRecord::SnapshotMeta(meta) => self.append_snapshot_meta(&meta),
        }
    }

    fn append_serialized(&mut self, record_type: u8, bytes: &[u8]) -> Result<(), WalError> {
        let total_len = RECORD_HEADER_LEN + bytes.len();
        if self.write_pos + total_len > self.mmap.len() {
            return Err(WalError {
                message: "wal capacity exceeded".to_string(),
            });
        }

        let header_pos = self.write_pos;
        self.mmap[header_pos] = record_type;
        self.mmap[header_pos + 1] = 0;
        self.mmap[header_pos + 2] = 0;
        self.mmap[header_pos + 3] = 0;
        let len_bytes = (bytes.len() as u32).to_le_bytes();
        self.mmap[header_pos + 4..header_pos + 8].copy_from_slice(&len_bytes);

        let payload_pos = header_pos + RECORD_HEADER_LEN;
        self.mmap[payload_pos..payload_pos + bytes.len()].copy_from_slice(bytes);

        self.write_pos += total_len;
        update_write_pos(&mut self.mmap, self.write_pos as u64)?;
        Ok(())
    }

    fn append_batch(&mut self, batch: &[SerializedRecord]) -> Result<(), WalError> {
        let total_len: usize = batch
            .iter()
            .map(|record| RECORD_HEADER_LEN + record.bytes.len())
            .sum();
        if self.write_pos + total_len > self.mmap.len() {
            return Err(WalError {
                message: "wal capacity exceeded".to_string(),
            });
        }

        for record in batch {
            self.append_serialized(record.record_type, &record.bytes)?;
        }

        if self.fsync {
            self.mmap.flush().map_err(|err| WalError {
                message: err.to_string(),
            })?;
            self.file.sync_data().map_err(|err| WalError {
                message: err.to_string(),
            })?;
        }

        Ok(())
    }
}

impl WalSink for Wal {
    fn append_command_and_events(
        &mut self,
        logged: &LoggedCommand,
        events: &[Event],
    ) -> Result<(), WalError> {
        let mut batch = Vec::with_capacity(1 + events.len());
        batch.push(SerializedRecord::new(WalRecordType::Command, logged)?);
        for event in events {
            batch.push(SerializedRecord::new(WalRecordType::Event, event)?);
        }
        self.append_batch(&batch)
    }

    fn append_events_only(&mut self, events: &[Event]) -> Result<(), WalError> {
        let mut batch = Vec::with_capacity(events.len());
        for event in events {
            batch.push(SerializedRecord::new(WalRecordType::Event, event)?);
        }
        self.append_batch(&batch)
    }

    fn append_snapshot_meta(&mut self, meta: &SnapshotMeta) -> Result<(), WalError> {
        let batch = [SerializedRecord::new(WalRecordType::SnapshotMeta, meta)?];
        self.append_batch(&batch)
    }
}

pub struct WalFanout {
    sinks: Vec<Box<dyn WalSink>>,
}

impl WalFanout {
    pub fn new(sinks: Vec<Box<dyn WalSink>>) -> Self {
        Self { sinks }
    }

    pub fn push(&mut self, sink: Box<dyn WalSink>) {
        self.sinks.push(sink);
    }

    pub fn len(&self) -> usize {
        self.sinks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sinks.is_empty()
    }
}

impl WalSink for WalFanout {
    fn append_command_and_events(
        &mut self,
        logged: &LoggedCommand,
        events: &[Event],
    ) -> Result<(), WalError> {
        for sink in &mut self.sinks {
            sink.append_command_and_events(logged, events)?;
        }
        Ok(())
    }

    fn append_events_only(&mut self, events: &[Event]) -> Result<(), WalError> {
        for sink in &mut self.sinks {
            sink.append_events_only(events)?;
        }
        Ok(())
    }

    fn append_snapshot_meta(&mut self, meta: &SnapshotMeta) -> Result<(), WalError> {
        for sink in &mut self.sinks {
            sink.append_snapshot_meta(meta)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum WalRecordType {
    Command = 1,
    Event = 2,
    SnapshotMeta = 3,
}

struct SerializedRecord {
    record_type: u8,
    bytes: Vec<u8>,
}

impl SerializedRecord {
    fn new<T: Serialize>(record_type: WalRecordType, value: &T) -> Result<Self, WalError> {
        let bytes = bincode::serialize(value).map_err(|err| WalError {
            message: err.to_string(),
        })?;
        Ok(Self {
            record_type: record_type as u8,
            bytes,
        })
    }
}

pub struct WalReader {
    mmap: Mmap,
    pos: usize,
    end: usize,
}

impl WalReader {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, WalError> {
        let file = File::open(path).map_err(|err| WalError {
            message: err.to_string(),
        })?;
        let mmap = unsafe { Mmap::map(&file) }.map_err(|err| WalError {
            message: err.to_string(),
        })?;
        let end = read_header(&mmap)?;
        Ok(Self {
            mmap,
            pos: WAL_HEADER_LEN,
            end: end as usize,
        })
    }
}

impl Iterator for WalReader {
    type Item = Result<WalRecord, WalError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos + RECORD_HEADER_LEN > self.end {
            return None;
        }
        let record_type = self.mmap[self.pos];
        let len = u32::from_le_bytes([
            self.mmap[self.pos + 4],
            self.mmap[self.pos + 5],
            self.mmap[self.pos + 6],
            self.mmap[self.pos + 7],
        ]) as usize;
        let payload_start = self.pos + RECORD_HEADER_LEN;
        let payload_end = payload_start + len;
        if payload_end > self.end {
            return Some(Err(WalError {
                message: "wal record truncated".to_string(),
            }));
        }

        let payload = &self.mmap[payload_start..payload_end];
        self.pos = payload_end;

        match record_type {
            x if x == WalRecordType::Command as u8 => {
                Some(deserialize_record(payload).map(WalRecord::Command))
            }
            x if x == WalRecordType::Event as u8 => {
                Some(deserialize_record(payload).map(WalRecord::Event))
            }
            x if x == WalRecordType::SnapshotMeta as u8 => {
                Some(deserialize_record(payload).map(WalRecord::SnapshotMeta))
            }
            _ => Some(Err(WalError {
                message: "wal record type unknown".to_string(),
            })),
        }
    }
}

fn deserialize_record<T: for<'de> Deserialize<'de>>(payload: &[u8]) -> Result<T, WalError> {
    bincode::deserialize(payload).map_err(|err| WalError {
        message: err.to_string(),
    })
}

fn write_header(mmap: &mut MmapMut, write_pos: u64) -> Result<(), WalError> {
    mmap[0..4].copy_from_slice(&WAL_MAGIC);
    mmap[4] = WAL_VERSION;
    mmap[5] = 0;
    mmap[6] = 0;
    mmap[7] = 0;
    update_write_pos(mmap, write_pos)?;
    Ok(())
}

fn update_write_pos(mmap: &mut MmapMut, write_pos: u64) -> Result<(), WalError> {
    mmap[8..16].copy_from_slice(&write_pos.to_le_bytes());
    Ok(())
}

fn read_header(mmap: &Mmap) -> Result<u64, WalError> {
    if mmap.len() < WAL_HEADER_LEN {
        return Err(WalError {
            message: "wal header truncated".to_string(),
        });
    }
    if mmap[0..4] != WAL_MAGIC {
        return Err(WalError {
            message: "wal magic mismatch".to_string(),
        });
    }
    if mmap[4] != WAL_VERSION {
        return Err(WalError {
            message: "wal version mismatch".to_string(),
        });
    }
    let write_pos = u64::from_le_bytes([
        mmap[8], mmap[9], mmap[10], mmap[11], mmap[12], mmap[13], mmap[14], mmap[15],
    ]);
    Ok(write_pos)
}
