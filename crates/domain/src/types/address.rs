use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Address(Box<[u8]>);

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("address cannot be empty")]
pub struct EmptyAddressError;

impl Address {
    pub fn new(bytes: impl Into<Box<[u8]>>) -> Result<Self, EmptyAddressError> {
        let bytes = bytes.into();
        if bytes.is_empty() {
            return Err(EmptyAddressError);
        }
        Ok(Self(bytes))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
