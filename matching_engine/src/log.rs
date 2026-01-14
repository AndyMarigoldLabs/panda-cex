use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::types::{Command, Event, TradingPair};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggedCommand {
    pub command_seq: u64,
    pub command: Command,
}

#[derive(Debug, Default)]
pub struct CommandLog {
    next_seq: HashMap<TradingPair, u64>,
    commands: Vec<LoggedCommand>,
}

impl CommandLog {
    pub fn append(&mut self, command: Command) -> LoggedCommand {
        let entry = self.next_seq.entry(command.trading_pair.clone()).or_insert(0);
        *entry += 1;
        let logged = LoggedCommand {
            command_seq: *entry,
            command,
        };
        self.commands.push(logged.clone());
        logged
    }

    pub fn iter(&self) -> impl Iterator<Item = &LoggedCommand> {
        self.commands.iter()
    }
}

#[derive(Debug, Default)]
pub struct EventLog {
    pub events: Vec<Event>,
}

#[derive(Debug, Clone)]
pub struct EventLogError {
    pub message: String,
}

pub trait EventSink {
    fn append_all(&mut self, events: &[Event]) -> Result<(), EventLogError>;
}

impl EventSink for EventLog {
    fn append_all(&mut self, events: &[Event]) -> Result<(), EventLogError> {
        self.events.extend_from_slice(events);
        Ok(())
    }
}
