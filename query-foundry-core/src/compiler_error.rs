use std::collections::HashMap;

use crate::{AggregateFunc, DataType, Expr, Field, QueryError, Result, ScalarValue, SortExpr};

pub struct ExprIterator<'a> {
    expr: &'a Expr,
}

impl<'a> ExprIterator<'a> {
    pub fn new(expr: &'a Expr) -> Self {
        Self { expr }
    }

    pub fn collect_columns(&self) -> Vec<crate::ColumnRef> {
        let mut cols = Vec::new();
        self._collect_columns(self.expr, &mut cols);
        cols
    }

    fn _collect_columns(&self, expr: &Expr, cols: &mut Vec<crate::ColumnRef>) {
        match expr {
            Expr::Column(c) => cols.push(c.clone()),
            Expr::Literal(_) => {}
            Expr::BinaryExpr { left, right, .. } => {
                self._collect_columns(left, cols);
                self._collect_columns(right, cols);
            }
            Expr::Alias { expr, .. } => self._collect_columns(expr, cols),
            Expr::Cast { expr, .. } => self._collect_columns(expr, cols),
            Expr::AggregateFunction { args, .. } => {
                for a in args {
                    self._collect_columns(a, cols);
                }
            }
        }
    }
}

pub fn evaluer_expr(
    expr: &Expr,
    schema: &crate::Schema,
    row: &HashMap<String, ScalarValue>,
) -> Result<ScalarValue> {
    match expr {
        Expr::Column(c) => row
            .get(&c.name)
            .cloned()
            .ok_or_else(|| QueryError::ExecutionError(format!("Colonne introuvable: {}", c.name))),
        Expr::Literal(v) => Ok(v.clone()),
        Expr::BinaryExpr { op, left, right } => {
            let l = evaluer_expr(left, schema, row)?;
            let r = evaluer_expr(right, schema, row)?;
            evaluer_binaire(op, &l, &r)
        }
        Expr::Alias { expr, .. } => evaluer_expr(expr, schema, row),
        Expr::Cast { .. } => unimplemented!("Cast non implémenté"),
        Expr::AggregateFunction { .. } => Err(QueryError::ExecutionError(
            "Dollar functions ne peuvent être évaluées qu'en mode agrégat".to_string(),
        )),
    }
}

fn evaluer_binaire(op: &crate::BinaryOp, left: &ScalarValue, right: &ScalarValue) -> Result<ScalarValue> {
    use ScalarValue::*;
    match (op, left, right) {
        (crate::BinaryOp::And, Boolean(l), Boolean(r)) => Ok(Boolean(*l && *r)),
        (crate::BinaryOp::Or, Boolean(l), Boolean(r)) => Ok(Boolean(*l || *r)),
        (crate::BinaryOp::Eq, l, r) => Ok(Boolean(l == r)),
        (crate::BinaryOp::Neq, l, r) => Ok(Boolean(l != r)),
        (crate::BinaryOp::Lt, l, r) => Ok(Boolean(l < r)),
        (crate::BinaryOp::LtEq, l, r) => Ok(Boolean(l <= r)),
        (crate::BinaryOp::Gt, l, r) => Ok(Boolean(l > r)),
        (crate::BinaryOp::GtEq, l, r) => Ok(Boolean(l >= r)),
        (crate::BinaryOp::Add, Int32(l), Int32(r)) => Ok(Int32(l + r)),
        (crate::BinaryOp::Add, Int64(l), Int64(r)) => Ok(Int64(l + r)),
        (crate::BinaryOp::Add, Float64(l), Float64(r)) => Ok(Float64(l + r)),
        (crate::BinaryOp::Sub, Int32(l), Int32(r)) => Ok(Int32(l - r)),
        (crate::BinaryOp::Sub, Int64(l), Int64(r)) => Ok(Int64(l - r)),
        (crate::BinaryOp::Sub, Float64(l), Float64(r)) => Ok(Float64(l - r)),
        (crate::BinaryOp::Mul, Int32(l), Int32(r)) => Ok(Int32(l * r)),
        (crate::BinaryOp::Mul, Int64(l), Int64(r)) => Ok(Int64(l * r)),
        (crate::BinaryOp::Mul, Float64(l), Float64(r)) => Ok(Float64(l * r)),
        (crate::BinaryOp::Div, Int32(l), Int32(r)) => {
            if *r == 0 {
                return Err(QueryError::ExecutionError("Division par zéro".to_string()));
            }
            Ok(Int32(l / r))
        }
        (crate::BinaryOp::Div, Int64(l), Int64(r)) => {
            if *r == 0 {
                return Err(QueryError::ExecutionError("Division par zéro".to_string()));
            }
            Ok(Int64(l / r))
        }
        (crate::BinaryOp::Div, Float64(l), Float64(r)) => {
            if *r == &0.0 {
                return Err(QueryError::ExecutionError("Division par zéro".to_string()));
            }
            Ok(Float64(l / r))
        }
        _ => Err(QueryError::TypeError(format!(
            "Type incompatible pour opération: {:?} avec {:?} et {:?}",
            op, left, right
        ))),
    }
}

pub fn est_egal_fonction(
    expr: &AggregateFunc,
    left: &Expr,
    right: &Expr,
    schema: &crate::Schema,
    row: &HashMap<String, ScalarValue>,
) -> bool {
    match expr {
        AggregateFunc::Count => true,
        AggregateFunc::CountDistinct => false,
        AggregateFunc::Sum => evaluer_aggregat_sum(left, schema, row).is_ok()
            && evaluer_aggregat_sum(right, schema, row).is_ok(),
        AggregateFunc::Avg => false,
        AggregateFunc::Min => true,
        AggregateFunc::Max => true,
    }
}

pub fn evaluer_aggregat_sum(expr: &Expr, schema: &crate::Schema, _row: &HashMap<String, ScalarValue>) -> Result<()> {
    if let Expr::AggregateFunction {
        func: AggregateFunc::Sum,
        args,
    } = expr
    {
        for a in args {
            evaluer_expr(a, schema, _row)?;
        }
        Ok(())
    } else {
        Err(QueryError::ExecutionError("Pas une fonction SUM".to_string()))
    }
}

pub fn struct_construction_sort(mut exprs: Vec<SortExpr>) -> Result<Vec<SortExpr>> {
    if exprs.is_empty() {
        return Err(QueryError::PlanError("ORDER BY vide".to_string()));
    }
    Ok(exprs)
}
