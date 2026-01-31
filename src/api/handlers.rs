use crate::config::AppConfig;
use crate::domain::logic::{handle_hcl_generation, InfrastructureIntent};
use crate::error::AppError;
use crate::infra::gitlab::GitLabClient;
use axum::{
    extract::{State},
    Json,
    response::IntoResponse,
};
use std::sync::Arc;
use tracing::info;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub gitlab: GitLabClient,
}

pub async fn health_check() -> impl IntoResponse {
    "OK"
}

pub async fn ready_check() -> impl IntoResponse {
    "READY"
}

pub async fn generate(
    State(state): State<AppState>,
    Json(payload): Json<InfrastructureIntent>,
) -> Result<impl IntoResponse, AppError> {
    info!("Received generation request for service: {}", payload.service_name);
    
    let result = handle_hcl_generation(
        state.config, 
        state.gitlab, 
        payload
    ).await?;
    
    Ok(Json(result))
}
