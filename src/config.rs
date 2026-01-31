use std::env;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub git_repo_path: String,
    pub gitlab_token: String,
    pub gitlab_base_url: String,
    pub gitlab_project_id: String,
}

impl AppConfig {
    pub fn load() -> Arc<Self> {
        Arc::new(Self {
            port: env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .expect("PORT must be a number"),
            
            git_repo_path: env::var("GIT_REPO_PATH")
                .unwrap_or_else(|_| "./repo".to_string()),
            
            // In k8s, this comes from the secret mounted or env var
            gitlab_token: env::var("GITLAB_TOKEN")
                .unwrap_or_else(|_| "dummy_token".to_string()),
                
            gitlab_base_url: env::var("GITLAB_BASE_URL")
                .unwrap_or_else(|_| "https://gitlab.com".to_string()),
                
            gitlab_project_id: env::var("GITLAB_PROJECT_ID")
                .unwrap_or_else(|_| "12345".to_string()),
        })
    }
}
