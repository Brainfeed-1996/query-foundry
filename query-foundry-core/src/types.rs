use std::vec;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub type QueryId = u64;
pub type PlanId = u64;
pub type TableId = u32;
pub type ColumnId = u32;
pub type OperatorId = u64;
pub type BatchId = u64;
pub type PartitionId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataType {
    Null,
    Boolean,
    Int32,
    Int64,
    Float64,
    String,
    Date,
    Timestamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ScalarValue {
    Null,
    Boolean(bool),
    Int32(i32),
    Int64(i64),
    Float64(f64),
    String(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub datatype: DataType,
    pub nullable: bool,
}

impl Field {
    pub const fn new(name: String, datatype: DataType, nullable: bool) -> Self {
        Self { name, datatype, nullable }
    }

    pub const fn not_null(name: String, datatype: DataType) -> Self {
        Self::new(name, datatype, false)
    }

    pub const fn nullable(name: String, datatype: DataType) -> Self {
        Self::new(name, datatype, true)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Schema {
    pub fields: Vec<Field>,
}

impl Schema {
    pub fn new(fields: Vec<Field>) -> Self {
        Self { fields }
    }

    pub fn empty() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.fields.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    pub fn field(&self, index: usize) -> Option<&Field> {
        self.fields.get(index)
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.name == name)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Statistics {
    pub row_count: u64,
    pub column_stats: Vec<ColumnStatistics>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ColumnStatistics {
    pub distinct_count: Option<u64>,
    pub null_count: Option<u64>,
    pub min_value: Option<ScalarValue>,
    pub max_value: Option<ScalarValue>,
}

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("Erreur de planification: {0}")]
    PlanError(String),
    #[error("Erreur d'exécution: {0}")]
    ExecutionError(String),
    #[error("Erreur de type: {0}")]
    TypeError(String),
    #[error("Erreur d'E/S: {0}")]
    IoError(String),
    #[error("Erreur de parsing: {0}")]
    ParseError(String),
}

pub type Result<T> = std::result::Result<T, QueryError>;
