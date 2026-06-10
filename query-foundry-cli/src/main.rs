use std::env;
use query_foundry_parser::Parser;
use query_foundry_optimizer::Optimizer;
use query_foundry_execution::{ExecNode, PhysicalPlan, PhysicalPlanner};

fn main() {
    let args: Vec<String> = env::args().collect();
    let sql = args.get(1).map(|s| s.as_str()).unwrap_or("SELECT 1;");
    let tokens = query_foundry_parser::tokenizer::Lexer::new(sql).tokenize().unwrap();
    let mut parser = Parser::new(tokens);
    let plan = parser.parse().unwrap();
    let opt = Optimizer::new();
    let optimized = opt.optimize(std::sync::Arc::new(plan));
    let planner = PhysicalPlanner::new();
    let physical = planner.create_physical_plan(&optimized);
    let logical_json = serde_json::to_string_pretty(&*optimized).unwrap();
    let physical_json = serde_json::to_string_pretty(&physical).unwrap();
    println!("Logical Plan:\n{}\n\nPhysical Plan:\n{}", logical_json, physical_json);
}
