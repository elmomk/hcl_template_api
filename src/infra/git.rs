use crate::error::AppError;
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{error, info};
use uuid::Uuid;

/// RAII Guard for Git Worktrees.
/// When this struct goes out of scope, the worktree is cleaned up.
pub struct WorktreeGuard {
    pub path: PathBuf,
    repo_root: PathBuf,
    branch_name: String,
}

impl WorktreeGuard {
    pub async fn create(repo_root: &str, branch_name: &str) -> Result<Self, AppError> {
        let uuid = Uuid::new_v4();
        let worktree_path = PathBuf::from(format!("/tmp/kratix-wt-{}", uuid));
        let repo_path = PathBuf::from(repo_root);

        info!("Creating worktree at {:?}", worktree_path);

        // We use spawn_blocking because Command is synchronous
        tokio::task::spawn_blocking(move || {
            // 1. Fetch latest to ensure we know about remote branches
            let _ = Command::new("git")
                .current_dir(&repo_path)
                .args(["fetch", "origin"])
                .output();

            // 2. Add worktree
            // git worktree add -b <branch> <path> origin/main
            // If branch exists, we might need a different strategy, but for this UUID based flow
            // we assume we are creating a new feature branch or checking out an existing one.
            // Simplified: create new branch off origin/main
            let output = Command::new("git")
                .current_dir(&repo_path)
                .args([
                    "worktree",
                    "add",
                    "-b",
                    branch_name,
                    worktree_path.to_str().unwrap(),
                ])
                .output()
                .map_err(|e| AppError::Git(format!("Failed to execute git worktree: {}", e)))?;

            if !output.status.success() {
                let err = String::from_utf8_lossy(&output.stderr);
                // Fallback: If branch exists, try checking it out without -b
                if err.contains("already exists") {
                     let _ = Command::new("git")
                        .current_dir(&repo_path)
                        .args([
                            "worktree",
                            "add",
                            worktree_path.to_str().unwrap(),
                            branch_name,
                        ])
                        .output();
                } else {
                    return Err(AppError::Git(format!("Git worktree failed: {}", err)));
                }
            }

            Ok(Self {
                path: worktree_path,
                repo_root: repo_path,
                branch_name: branch_name.to_string(),
            })
        })
        .await
        .map_err(|e| AppError::Git(e.to_string()))?
    }

    pub fn commit_and_push(&self, message: &str) -> Result<(), AppError> {
        let dir = &self.path;

        run_git(dir, &["add", "."])?;
        run_git(dir, &["commit", "-m", message])?;
        // Push to origin <branch>
        run_git(dir, &["push", "origin", &self.branch_name, "--force"])?;

        Ok(())
    }
}

// Cleanup logic
impl Drop for WorktreeGuard {
    fn drop(&mut self) {
        let path = self.path.clone();
        let repo = self.repo_root.clone();
        
        // We cannot use async in Drop, so we use std::thread or pure sync calls.
        // Also, we explicitly ignore errors here to avoid panicking in a panic.
        let _ = std::process::Command::new("rm")
            .args(["-rf", path.to_str().unwrap()])
            .output();
            
        let _ = std::process::Command::new("git")
            .current_dir(repo)
            .args(["worktree", "prune"])
            .output();
            
        info!("Cleaned up worktree at {:?}", path);
    }
}

fn run_git(dir: &Path, args: &[&str]) -> Result<(), AppError> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| AppError::Git(e.to_string()))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        // Ignore "nothing to commit" errors
        if err.contains("nothing to commit") {
            return Ok(());
        }
        return Err(AppError::Git(format!("Git command {:?} failed: {}", args, err)));
    }
    Ok(())
}
