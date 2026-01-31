mod api;
mod config;
mod domain;
mod error;
mod infra;

use crate::api::handlers::{generate, health_check, ready_check, AppState};
use crate::config::AppConfig;
use crate::infra::gitlab::GitLabClient;
use crate::infra::telemetry::init_telemetry;
use axum::{
    routing::{get, post},
    Router,
};
use metrics_exporter_prometheus::PrometheusHandle;
use std::future::ready;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() {
    // 1. Initialize Telemetry
    let recorder_handle = init_telemetry();

    // 2. Load Config
    let config = AppConfig::load();
    info!("Starting Kratix HCL Generator on port {}", config.port);

    // 3. Initialize Infra Clients
    let gitlab_client = GitLabClient::new(config.clone());

    let app_state = AppState {
        config: config.clone(),
        gitlab: gitlab_client,
    };

    // 4. Build Router
    let app = Router::new()
        .route("/healthz", get(health_check))
        .route("/readyz", get(ready_check))
        .route("/metrics", get(move || ready(recorder_handle.render())))
        .route("/generate", post(generate))
        .with_state(app_state);

    // 5. Run Server
    let addr = format!("0.0.0.0:{}", config.port);
    let listener = TcpListener::bind(&addr).await.unwrap();
    
    axum::serve(listener, app)
        .await
        .unwrap();
}
