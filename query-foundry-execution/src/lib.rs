#![warn(clippy::all)]

#![warn(clippy::all)]

pub mod exec_node;
pub mod physical_plan;

pub use exec_node::ExecNode;
pub use physical_plan::{PhysicalPlan, PhysicalPlanner};