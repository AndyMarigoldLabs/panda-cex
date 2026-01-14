use crate::log::LoggedCommand;
use crate::spsc::SpscProducer;
use crate::types::{Command, TradingPair};

#[derive(Debug, Clone)]
pub enum SequencerError {
    WrongTradingPair { expected: TradingPair, got: TradingPair },
    RingFull,
}

#[derive(Debug)]
pub struct Sequencer {
    trading_pair: TradingPair,
    next_seq: u64,
    producer: SpscProducer<LoggedCommand>,
}

impl Sequencer {
    pub fn new(trading_pair: TradingPair, producer: SpscProducer<LoggedCommand>) -> Self {
        Self {
            trading_pair,
            next_seq: 0,
            producer,
        }
    }

    pub fn trading_pair(&self) -> &TradingPair {
        &self.trading_pair
    }

    pub fn submit(&mut self, command: &Command) -> Result<LoggedCommand, SequencerError> {
        if command.trading_pair != self.trading_pair {
            return Err(SequencerError::WrongTradingPair {
                expected: self.trading_pair.clone(),
                got: command.trading_pair,
            });
        }

        let command_seq = self.next_seq.saturating_add(1);
        let logged = LoggedCommand {
            command_seq,
            command: command.clone(),
        };
        if let Err(_logged) = self.producer.try_push(logged.clone()) {
            return Err(SequencerError::RingFull);
        }
        self.next_seq = command_seq;
        Ok(logged)
    }

    pub fn queue_depth(&self) -> usize {
        self.producer.len()
    }

    pub fn capacity(&self) -> usize {
        self.producer.capacity()
    }
}
