use anyhow;
use serde::{ser::Serializer, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    E(#[from] anyhow::Error),
}

impl Serialize for AppError {
    fn serialize<T>(&self, serializer: T) -> Result<T::Ok, T::Error>
    where
        T: Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}
