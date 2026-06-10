use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router, Json, http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use query_foundry_parser::Parser;
use query_foundry_optimizer::Optimizer;
use query_foundry_core::{QueryError, logical_plan::LogicalOpType};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QueryRequest {
    sql: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QueryResponse {
    ok: bool,
    logical_plan: Option<String>,
    physical_plan: Option<String>,
    error: Option<String>,
}

struct AppState {
    optimizer: Optimizer,
    planner: query_foundry_execution::PhysicalPlanner,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let state = AppState {
        optimizer: Optimizer::new(),
        planner: query_foundry_execution::PhysicalPlanner::new(),
    };

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/query", post(handle_query))
        .route("/plans/logical", get(logical_demos))
        .route("/plans/physical", get(|| async { "{}" }))
        .route("/benchmarks", get(|| async { "[]" }))
        .with_state(std::sync::Arc::new(state));

    let addr = "0.0.0.0:8080";
    info!("Query Foundry server listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handle_query(
    state: axum::extract::State<std::sync::Arc<AppState>>,
    Json(req): Json<QueryRequest>,
) -> (StatusCode, Json<QueryResponse>) {
    let tokens = match query_foundry_parser::tokenizer::Lexer::new(&req.sql).tokenize() {
        Ok(t) => t,
        Err(e) => {
            error!("tokenize error: {}", e);
            return (
                StatusCode::BAD_REQUEST,
                Json(QueryResponse { ok: false, logical_plan: None, physical_plan: None, error: Some(e) }),
            );
        }
    };
    let mut parser = Parser::new(tokens);
    let logical_plan = match parser.parse() {
        Ok(lp) => lp,
        Err(e) => {
            error!("parse error: {}", e);
            return (
                StatusCode::BAD_REQUEST,
                Json(QueryResponse { ok: false, logical_plan: None, physical_plan: None, error: Some(e) }),
            );
        }
    };
    let optimized = state.optimizer.optimize(std::sync::Arc::new(logical_plan));
    let physical_plan = state.planner.create_physical_plan(&optimized);

    let logical_json = serde_json::to_string_pretty(&*optimized);
    let physical_json = serde_json::to_string_pretty(&physical_plan);

    match (logical_json, physical_json) {
        (Ok(lj), Ok(pj)) => (
            StatusCode::OK,
            Json(QueryResponse { ok: true, logical_plan: Some(lj), physical_plan: Some(pj), error: None }),
        ),
        (Err(e), _) => {
            error!("serialize error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(QueryResponse { ok: false, logical_plan: None, physical_plan: None, error: Some(e.to_string()) }),
            )
        }
    }
}

async fn logical_demos() -> (StatusCode, Json<Vec<String>>) {
    let queries = vec![
        "SELECT * FROM users WHERE age > 30;".to_string(),
        "SELECT department, COUNT(*) FROM employees GROUP BY department;".to_string(),
        "SELECT name FROM users ORDER BY age DESC LIMIT 10;".to_string(),
    ];
    let mut out = Vec::new();
    for sql in queries {
        if let Ok(tokens) = query_foundry_parser::tokenizer::Lexer::new(&sql).tokenize() {
            let mut parser = Parser::new(tokens);
            if let Ok(lp) = parser.parse() {
                if let Ok(json) = serde_json::to_string_pretty(&lp) {
                    out.push(json);
                }
            }
        }
    }
    (StatusCode::OK, Json(out))
}
