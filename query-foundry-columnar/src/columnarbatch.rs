use std::sync::Arc;

use serde::{Serialize, Deserialize};
use crate::types::{DataType, Field, QueryError, Result, ScalarValue, Schema};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnarBatch {
    pub columns: Vec<Vec<ScalarValue>>,
    pub row_count: usize,
    pub schema: Vec<Field>,
}

impl ColumnarBatch {
    pub fn new(schema: Vec<Field>, capacity: usize) -> Self {
        let columns = schema.iter().map(|_| Vec::with_capacity(capacity)).collect();
        Self { columns, row_count: 0, schema }
    }

    pub fn push_row(&mut self, values: &[ScalarValue]) -> Result<(), QueryError> {
        if values.len() != self.columns.len() {
            return Err(QueryError::ExecutionError(format!(
                "Nombre de valeurs attendu {}, reçu {}",
                self.columns.len(),
                values.len()
            )));
        }
        for (i, value) in values.iter().enumerate() {
            self.columns[i].push(value.clone());
        }
        self.row_count += 1;
        Ok(())
    }

    pub fn column(&self, index: usize) -> Option<&Vec<ScalarValue>> {
        self.columns.get(index)
    }

    pub fn batch_size(&self) -> usize {
        self.row_count
    }

    pub fn is_empty(&self) -> bool {
        self.row_count == 0
    }

    pub fn num_columns(&self) -> usize {
        self.schema.len()
    }

    pub fn slice(&self, start: usize, end: usize) -> Result<ColumnarBatch, QueryError> {
        if end > self.row_count || start > end {
            return Err(QueryError::ExecutionError("Indices invalides".to_string()));
        }
        let slice_columns: Vec<Vec<ScalarValue>> = self.columns
            .iter()
            .map(|col| col[start..end].to_vec())
            .collect();
        Ok(ColumnarBatch {
            columns: slice_columns,
            row_count: end - start,
            schema: self.schema.clone(),
        })
    }

    pub fn filter_from(&self, predicate: &[bool]) -> Result<ColumnarBatch, QueryError> {
        if predicate.len() != self.row_count {
            return Err(QueryError::ExecutionError(
                "Longueur du prédicat invalide".to_string(),
            ));
        }
        let mut filtered = ColumnarBatch::new(self.schema.clone(), self.row_count);
        for row_idx in 0..self.row_count {
            if predicate[row_idx] {
                let row: Vec<ScalarValue> = self.columns.iter().map(|col| col[row_idx].clone()).collect();
                filtered.push_row(&row)?;
            }
        }
        Ok(filtered)
    }

    pub fn memory_footprint(&self) -> usize {
        self.row_count * self.schema.iter().fold(0, |acc, f| {
            let col_size = f.datatype.size_in_bytes().unwrap_or(24);
            acc + col_size
        })
    }
}
