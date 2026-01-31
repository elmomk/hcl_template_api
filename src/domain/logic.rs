use crate::config::AppConfig;
use crate::error::AppError;
use crate::infra::git::WorktreeGuard;
use crate::infra::gitlab::GitLabClient;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::fs;

#[derive(Deserialize, Serialize, Debug)]
pub struct InfrastructureIntent {
    pub service_name: String,
    pub instance_type: String,
    pub environment: String,
}

#[derive(Serialize)]
pub struct GenerationResult {
    pub status: String,
    pub branch: String,
    pub mr_url: String,
}

pub async fn handle_hcl_generation(
    config: Arc<AppConfig>,
    gitlab: GitLabClient,
    intent: InfrastructureIntent,
) -> Result<GenerationResult, AppError> {
    
    // 1. Determine Branch Name
    let branch_name = format!("feature/{}", intent.service_name);
    
    // 2. Create Git Worktree (Isolated Environment)
    // This creates /tmp/kratix-wt-<uuid>
    let worktree = WorktreeGuard::create(&config.git_repo_path, &branch_name).await?;

    // 3. Generate HCL Content
    // We map the incoming JSON to a simplified HCL structure
    let hcl_content = generate_hcl_string(&intent)?;
    
    // 4. Write File to Worktree
    let file_path = worktree.path.join("terragrunt.hcl");
    fs::write(file_path, hcl_content).await.map_err(|e| AppError::Git(e.to_string()))?;

    // 5. Commit and Push (Sync blocking operation wrapped in logic)
    // We move this to a blocking task if it was heavy, but commit is fast.
    tokio::task::spawn_blocking(move || {
        worktree.commit_and_push(&format!("feat: update infra for {}", intent.service_name))
    }).await.map_err(|e| AppError::Git(e.to_string()))??;
    
    // Note: worktree is Dropped here, triggering cleanup automatically!

    // 6. Create/Check Merge Request
    let mr_url = gitlab.ensure_merge_request(
        &branch_name, 
        &format!("Infrastructure Update: {}", intent.service_name)
    ).await?;

    Ok(GenerationResult {
        status: "success".to_string(),
        branch: branch_name,
        mr_url,
    })
}

fn generate_hcl_string(intent: &InfrastructureIntent) -> Result<String, AppError> {
    // Using hcl-rs to build the structure safely
    let mut inputs = hcl::Map::new();
    inputs.insert("service_name".into(), intent.service_name.clone().into());
    inputs.insert("instance_type".into(), intent.instance_type.clone().into());
    inputs.insert("environment".into(), intent.environment.clone().into());

    let body = hcl::Body::builder()
        .add_attribute("inputs", inputs)
        .build();

    hcl::to_string(&body).map_err(|e| AppError::HclGeneration(e.to_string()))
}
