use crate::types::{
    address::Address,
    amount::{Amount, AmountError},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    from: Address,
    to: Address,
    amount: Amount,
    fee: Amount,
    nonce: u64,
    signature: Box<[u8]>,
}

impl Transaction {
    pub fn new(
        from: Address,
        to: Address,
        amount: Amount,
        fee: Amount,
        nonce: u64,
        signature: impl Into<Box<[u8]>>,
    ) -> Self {
        Self {
            from,
            to,
            amount,
            fee,
            nonce,
            signature: signature.into(),
        }
    }

    pub fn from(&self) -> &Address {
        &self.from
    }

    pub fn to(&self) -> &Address {
        &self.to
    }

    pub fn amount(&self) -> &Amount {
        &self.amount
    }

    pub fn fee(&self) -> &Amount {
        &self.fee
    }

    pub fn nonce(&self) -> u64 {
        self.nonce
    }

    pub fn signature(&self) -> &[u8] {
        &self.signature
    }

    pub fn total_outflow(&self) -> Result<Amount, AmountError> {
        self.amount.checked_add(&self.fee)
    }
}
