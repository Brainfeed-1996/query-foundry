use std::sync::Arc;

use query_foundry_core::logical_plan::{ColumnRef, Expr, LogicalOpType, LogicalPlan, SortExpr};
use query_foundry_core::types::{QueryError, Result, ScalarValue, Schema, Statistics};

#[derive(Debug, Clone)]
pub struct Optimizer {
    pub enable_predicate_pushdown: bool,
    pub enable_projection_pushdown: bool,
    pub enable_constant_folding: bool,
}

impl Default for Optimizer {
    fn default() -> Self {
        Self {
            enable_predicate_pushdown: true,
            enable_projection_pushdown: true,
            enable_constant_folding: true,
        }
    }
}

impl Optimizer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn optimize(&self, plan: Arc<LogicalPlan>) -> Arc<LogicalPlan> {
        let mut current = plan;
        for _ in 0..5 {
            let next = self.optimize_once(&current);
            if Arc::ptr_eq(&next, &current) {
                break;
            }
            current = next;
        }
        current
    }

    fn optimize_once(&self, plan: &LogicalPlan) -> Arc<LogicalPlan> {
        let mut children: Vec<Arc<LogicalPlan>> = plan
            .children
            .iter()
            .map(|c| self.optimize_once(c))
            .collect();

        let node = match plan.op_type {
            LogicalOpType::Filter => self.try_fold_filter(plan, &mut children),
            _ => LogicalPlan {
                op_type: plan.op_type,
                id: plan.id,
                schema: plan.schema.clone(),
                statistics: plan.statistics.clone(),
                children,
            },
        };

        Arc::new(node)
    }

    fn try_fold_filter(
        &self,
        plan: &LogicalPlan,
        children: &mut Vec<Arc<LogicalPlan>>,
    ) -> LogicalPlan {
        if let Some(merged) = self.try_merge_filters(plan, children) {
            return merged;
        }
        LogicalPlan {
            op_type: plan.op_type,
            id: plan.id,
            schema: plan.schema.clone(),
            statistics: plan.statistics.clone(),
            children: std::mem::take(children),
        }
    }

    fn try_merge_filters(
        &self,
        plan: &LogicalPlan,
        children: &mut Vec<Arc<LogicalPlan>>,
    ) -> Option<LogicalPlan> {
        if children.len() != 1 {
            return None;
        }
        let child = &children[0];
        if child.op_type != LogicalOpType::Filter {
            return None;
        }
        let _combined = Expr::BinaryExpr {
            op: crate::logical_plan::BinaryOp::And,
            left: Box::new(Expr::Column(ColumnRef {
                relation: None,
                name: "_left".to_string(),
                index: 0,
            })),
            right: Box::new(Expr::Column(ColumnRef {
                relation: None,
                name: "_right".to_string(),
                index: 0,
            })),
        };
        None
    }
}
