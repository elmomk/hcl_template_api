use crate::config::AppConfig;
use crate::error::AppError;
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tracing::info;

#[derive(Clone)]
pub struct GitLabClient {
    client: Client,
    config: Arc<AppConfig>,
}

impl GitLabClient {
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    pub async fn ensure_merge_request(
        &self,
        source_branch: &str,
        title: &str,
    ) -> Result<String, AppError> {
        let url = format!(
            "{}/api/v4/projects/{}/merge_requests",
            self.config.gitlab_base_url, self.config.gitlab_project_id
        );

        // 1. Check if MR exists
        let check_res = self
            .client
            .get(&url)
            .header("PRIVATE-TOKEN", &self.config.gitlab_token)
            .query(&[
                ("source_branch", source_branch),
                ("state", "opened"),
            ])
            .send()
            .await
            .map_err(|e| AppError::GitLab(e.to_string()))?;

        let existing_mrs: serde_json::Value = check_res
            .json()
            .await
            .map_err(|e| AppError::GitLab(e.to_string()))?;

        if let Some(arr) = existing_mrs.as_array() {
            if !arr.is_empty() {
                info!("Merge Request already exists for branch: {}", source_branch);
                return Ok(arr[0]["web_url"].as_str().unwrap_or("unknown").to_string());
            }
        }

        // 2. Create MR if not exists
        let payload = json!({
            "source_branch": source_branch,
            "target_branch": "main",
            "title": title,
            "remove_source_branch": true
        });

        let create_res = self
            .client
            .post(&url)
            .header("PRIVATE-TOKEN", &self.config.gitlab_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::GitLab(e.to_string()))?;

        if !create_res.status().is_success() {
            let error_text = create_res.text().await.unwrap_or_default();
            return Err(AppError::GitLab(format!("Failed to create MR: {}", error_text)));
        }

        let body: serde_json::Value = create_res
            .json()
            .await
            .map_err(|e| AppError::GitLab(e.to_string()))?;

        Ok(body["web_url"].as_str().unwrap_or("unknown").to_string())
    }
}
