use std::sync::Arc;

use query_foundry_core::types::{DataType, Field, QueryError, Result, ScalarValue, Schema, Statistics};
use query_foundry_core::logical_plan::LogicalPlan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhysicalOpType {
    TableScan,
    Filter,
    Projection,
    HashAggregate,
    Sort,
    SortMergeJoin,
    NestedLoopJoin,
    Shuffle,
    Limit,
}

#[derive(Debug, Clone)]
pub struct PhysicalPlan {
    pub op_type: PhysicalOpType,
    pub schema: Vec<Field>,
    pub children: Vec<Arc<PhysicalPlan>>,
    pub estimated_cost: f64,
    pub estimated_rows: usize,
}

impl PhysicalPlan {
    pub fn new(
        op_type: PhysicalOpType,
        schema: Vec<Field>,
        children: Vec<Arc<PhysicalPlan>>,
        estimated_cost: f64,
        estimated_rows: usize,
    ) -> Self {
        Self {
            op_type,
            schema,
            children,
            estimated_cost,
            estimated_rows,
        }
    }

    pub fn cardinality(&self) -> usize {
        self.estimated_rows
    }

    pub fn cost(&self) -> f64 {
        self.estimated_cost
    }
}

#[derive(Debug, Default)]
pub struct PhysicalPlanner {
    pub enable_hash_aggregate: bool,
    pub enable_hash_join: bool,
    pub enable_sort_merge: bool,
}

impl PhysicalPlanner {
    pub fn new() -> Self {
        Self {
            enable_hash_aggregate: true,
            enable_hash_join: true,
            enable_sort_merge: true,
        }
    }

    pub fn create_physical_plan(
        &self,
        logical: &crate::LogicalPlan,
    ) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        use crate::logical_plan::LogicalOpType::{self, *};
        let child_ref = if !logical.children.is_empty() {
            &logical.children[0]
        } else {
            &Arc::new(crate::logical_plan::LogicalPlan {
                op_type: LogicalOpType::Values,
                id: 0,
                schema: logical.schema.clone(),
                statistics: Statistics::default(),
                children: vec![],
            })
        };
        match logical.op_type {
            TableScan => self.plan_table_scan(logical),
            Filter => self.plan_filter(logical),
            Project => self.plan_projection(logical),
            Aggregate => self.plan_aggregate(logical),
            Sort => self.plan_sort(logical),
            Limit => self.plan_limit(logical),
            Join => self.plan_join(logical),
        }
    }

    fn plan_table_scan(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        let schema = logical.schema.fields.clone();
        let rows = logical.statistics.row_count as usize;
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::TableScan,
            schema,
            vec![],
            1.0,
            rows,
        )))
    }

    fn plan_filter(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        let child = self.create_physical_plan(&logical.children[0])?;
        let schema = logical.schema.fields.clone();
        let rows = ((child.cardinality() as f64) * 0.1) as usize;
        let cost = child.cost() * 2.0;
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::Filter,
            schema,
            vec![child],
            cost,
            rows,
        )))
    }

    fn plan_projection(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        let child = self.create_physical_plan(&logical.children[0])?;
        let schema = logical.schema.fields.clone();
        let rows = child.cardinality();
        let cost = child.cost() * 1.1;
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::Projection,
            schema,
            vec![child],
            cost,
            rows,
        )))
    }

    fn plan_aggregate(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        let child = self.create_physical_plan(&logical.children[0])?;
        let schema = logical.schema.fields.clone();
        let rows = 1;
        let cost = if self.enable_hash_aggregate {
            child.cost() * 3.0
        } else {
            child.cost() * 6.0
        };
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::HashAggregate,
            schema,
            vec![child],
            cost,
            rows,
        )))
    }

    fn plan_sort(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        let child = self.create_physical_plan(&logical.children[0])?;
        let schema = logical.schema.fields.clone();
        let rows = child.cardinality();
        let cost = child.cost() * 4.5;
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::Sort,
            schema,
            vec![child],
            cost,
            rows,
        )))
    }

    fn plan_limit(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        let child = self.create_physical_plan(&logical.children[0])?;
        let schema = logical.schema.fields.clone();
        let rows = 1;
        let cost = child.cost() * 1.2;
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::Limit,
            schema,
            vec![child],
            cost,
            rows,
        )))
    }

    fn plan_join(&self, logical: &LogicalPlan) -> Result<Arc<PhysicalPlan>, crate::QueryError> {
        if logical.children.len() < 2 {
            return Err(QueryError::PlanError("Join physique nécessite deux enfants".to_string()));
        }
        let left = self.create_physical_plan(&logical.children[0])?;
        let right = if logical.children.len() > 1 {
            self.create_physical_plan(&logical.children[1])?
        } else {
            return Err(crate::QueryError::PlanError("Join missing right child".to_string()));
        };
        let schema = logical.schema.fields.clone();
        let rows = ((left.cardinality() as f64) * (right.cardinality() as f64)).sqrt() as usize;
        let cost = if self.enable_hash_join {
            (left.cost() + right.cost()) * 4.0
        } else {
            (left.cost() + right.cost()) * 8.0
        };
        Ok(Arc::new(PhysicalPlan::new(
            PhysicalOpType::SortMergeJoin,
            schema,
            vec![left, right],
            cost,
            rows,
        )))
    }
}
