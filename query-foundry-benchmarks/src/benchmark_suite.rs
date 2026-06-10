use std::time::Instant;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub name: String,
    pub duration_ms: u64,
    pub throughput_rows_per_sec: f64,
    pub memory_bytes: usize,
}

pub trait BenchmarkCase {
    fn name(&self) -> &str;
    fn run(&mut self) -> BenchmarkResult;
}

pub struct BenchmarkSuite {
    cases: Vec<Box<dyn BenchmarkCase>>,
    results: Vec<BenchmarkResult>,
}

impl BenchmarkSuite {
    pub fn new() -> Self {
        Self { cases: Vec::new(), results: Vec::new() }
    }

    pub fn register(&mut self, case: Box<dyn BenchmarkCase>) {
        self.cases.push(case);
    }

    pub fn run_all(&mut self) -> &Vec<BenchmarkResult> {
        self.results.clear();
        for case in &mut self.cases {
            self.results.push(case.run());
        }
        &self.results
    }
}

impl Default for BenchmarkSuite {
    fn default() -> Self {
        Self::new()
    }
}
