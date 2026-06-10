use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ExecNode {
    Values { rows: Vec<Vec<ScalarValue>>, columns: Vec<String> },
    Projection { expressions: Vec<ExprSerializable>, schema: SchemaSerializable, input: Box<ExecNode> },
    Filter { predicate: ExprSerializable, input: Box<ExecNode> },
    Aggregate { keys: Vec<String>, aggregates: Vec<AggregateExpr>, schema: SchemaSerializable, input: Box<ExecNode> },
    Sort { expressions: Vec<SortExpression>, input: Box<ExecNode> },
    Limit { limit: u64, input: Box<ExecNode> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaSerializable {
    pub columns: Vec<ColumnDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnDef {
    pub name: String,
    pub nullable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ExprSerializable {
    Column { name: String },
    Literal { value: ScalarValue },
    Binary { op: String, left: Box<ExprSerializable>, right: Box<ExprSerializable> },
    Alias { expr: Box<ExprSerializable>, alias: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ScalarValue {
    Null,
    Boolean(bool),
    Int32(i32),
    Int64(i64),
    Float64(f64),
    String(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortExpression {
    pub key: String,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "func", rename_all = "lowercase")]
pub enum AggregateExpr {
    Count { argument: Option<ExprSerializable> },
    Sum { argument: ExprSerializable },
    Avg { argument: ExprSerializable },
    Min { argument: ExprSerializable },
    Max { argument: ExprSerializable },
    CountDistinct { argument: ExprSerializable },
}

impl ExecNode {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
