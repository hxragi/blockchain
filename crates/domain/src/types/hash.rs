use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hash(Box<[u8]>);

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("hash cannot be empty")]
pub struct EmptyHashError;

impl Hash {
    pub fn new(bytes: impl Into<Box<[u8]>>) -> Result<Self, EmptyHashError> {
        let bytes = bytes.into();
        if bytes.is_empty() {
            return Err(EmptyHashError);
        }
        Ok(Self(bytes))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
