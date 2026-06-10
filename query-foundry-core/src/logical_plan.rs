use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{OperatorId, Statistics};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Copy)]
pub enum LogicalOpType {
    TableScan,
    Filter,
    Project,
    Aggregate,
    Sort,
    Limit,
    Join,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnRef {
    pub relation: Option<String>,
    pub name: String,
    pub index: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SortExpr {
    pub expr: Expr,
    pub asc: bool,
    pub nulls_first: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Column(ColumnRef),
    Literal(ScalarValue),
    BinaryExpr {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Alias {
        expr: Box<Expr>,
        alias: String,
    },
    Cast {
        expr: Box<Expr>,
        datatype: DataType,
    },
    AggregateFunction {
        func: AggregateFunc,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOp {
    Eq,
    Neq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
    Add,
    Sub,
    Mul,
    Div,
    Modulo,
    Like,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AggregateFunc {
    Count,
    Sum,
    Avg,
    Min,
    Max,
    CountDistinct,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogicalPlan {
    pub op_type: LogicalOpType,
    pub id: OperatorId,
    pub schema: Schema,
    pub statistics: Statistics,
    pub children: Vec<Arc<LogicalPlan>>,
}

impl LogicalPlan {
    pub fn new(
        op_type: LogicalOpType,
        schema: Schema,
        statistics: Statistics,
        children: Vec<Arc<LogicalPlan>>,
    ) -> Self {
        let id = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            (&op_type, &schema, &children).hash(&mut hasher);
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64;
            hasher.finish() ^ ts
        };
        Self {
            op_type,
            id,
            schema,
            statistics,
            children,
        }
    }
}
