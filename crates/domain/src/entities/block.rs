use crate::{
    entities::transaction::Transaction,
    types::{hash::Hash, timestamp::Timestamp},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    index: u64,
    timestamp: Timestamp,
    previous_hash: Hash,
    transactions: Box<[Transaction]>,
    merkle_root: Hash,
    nonce: u64,
    hash: Hash,
}

impl Block {
    pub fn new(
        index: u64,
        timestamp: Timestamp,
        previous_hash: Hash,
        transactions: impl Into<Box<[Transaction]>>,
        merkle_root: Hash,
        nonce: u64,
        hash: Hash,
    ) -> Self {
        Self {
            index,
            timestamp,
            previous_hash,
            transactions: transactions.into(),
            merkle_root,
            nonce,
            hash,
        }
    }

    pub fn index(&self) -> u64 {
        self.index
    }

    pub fn timestamp(&self) -> Timestamp {
        self.timestamp
    }

    pub fn previous_hash(&self) -> &Hash {
        &self.previous_hash
    }

    pub fn transactions(&self) -> &[Transaction] {
        &self.transactions
    }

    pub fn merkle_root(&self) -> &Hash {
        &self.merkle_root
    }

    pub fn nonce(&self) -> u64 {
        self.nonce
    }

    pub fn hash(&self) -> &Hash {
        &self.hash
    }
}
