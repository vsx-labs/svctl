use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::process::Command;
use thiserror::Error;

use crate::resource::Resource;

// First, let's define our spec and state types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserSpec {
    username: String,
    shell: String,
    home_dir: Option<String>,
    groups: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserState {
    exists: bool,
    username: String,
    shell: String,
    home_dir: String,
    groups: Vec<String>,
}

#[derive(Error, Debug)]
pub enum UserError {
    #[error("Failed to execute system command: {0}")]
    CommandError(String),
    #[error("User not found: {0}")]
    UserNotFound(String),
    #[error("Failed to parse user info: {0}")]
    ParseError(String),
}

pub struct UbuntuUser {
    spec: UserSpec,
    id: String,
}

#[async_trait]
impl Resource for UbuntuUser {
    type Spec = UserSpec;
    type State = UserState;
    type Error = UserError;
    type ID = String;

    async fn reconcile(&self, spec: &Self::Spec) -> Result<(), Self::Error> {
        let current = self.current_state().await?;

        if !current.exists {
            // Create user if doesn't exist
            let mut cmd = Command::new("useradd");
            cmd.arg(&spec.username).arg("-s").arg(&spec.shell);

            if let Some(home) = &spec.home_dir {
                cmd.arg("-m").arg("-d").arg(home);
            }

            if !spec.groups.is_empty() {
                cmd.arg("-G").arg(spec.groups.join(","));
            }

            let output = cmd
                .output()
                .map_err(|e| UserError::CommandError(e.to_string()))?;

            if !output.status.success() {
                return Err(UserError::CommandError(
                    String::from_utf8_lossy(&output.stderr).to_string(),
                ));
            }
        } else {
            // Modify existing user if needed
            if current.shell != spec.shell {
                let output = Command::new("usermod")
                    .arg("-s")
                    .arg(&spec.shell)
                    .arg(&spec.username)
                    .output()
                    .map_err(|e| UserError::CommandError(e.to_string()))?;

                if !output.status.success() {
                    return Err(UserError::CommandError(
                        String::from_utf8_lossy(&output.stderr).to_string(),
                    ));
                }
            }

            // Update groups if needed
            if current.groups != spec.groups {
                let output = Command::new("usermod")
                    .arg("-G")
                    .arg(spec.groups.join(","))
                    .arg(&spec.username)
                    .output()
                    .map_err(|e| UserError::CommandError(e.to_string()))?;

                if !output.status.success() {
                    return Err(UserError::CommandError(
                        String::from_utf8_lossy(&output.stderr).to_string(),
                    ));
                }
            }
        }

        Ok(())
    }

    async fn current_state(&self) -> Result<Self::State, Self::Error> {
        let username = &self.spec.username;

        // Check if user exists and get their info
        let output = Command::new("getent")
            .arg("passwd")
            .arg(username)
            .output()
            .map_err(|e| UserError::CommandError(e.to_string()))?;

        if !output.status.success() {
            return Ok(UserState {
                exists: false,
                username: username.clone(),
                shell: String::new(),
                home_dir: String::new(),
                groups: vec![],
            });
        }

        // Parse passwd entry
        let passwd_entry = String::from_utf8_lossy(&output.stdout);
        let fields: Vec<&str> = passwd_entry.split(':').collect();

        if fields.len() < 7 {
            return Err(UserError::ParseError("Invalid passwd entry".to_string()));
        }

        // Get groups
        let groups_output = Command::new("groups")
            .arg(username)
            .output()
            .map_err(|e| UserError::CommandError(e.to_string()))?;

        let groups = if groups_output.status.success() {
            String::from_utf8_lossy(&groups_output.stdout)
                .split(':')
                .nth(1)
                .unwrap_or("")
                .trim()
                .split_whitespace()
                .map(String::from)
                .collect()
        } else {
            vec![]
        };

        Ok(UserState {
            exists: true,
            username: username.clone(),
            shell: fields[6].trim().to_string(),
            home_dir: fields[5].trim().to_string(),
            groups,
        })
    }

    async fn desired_state(&self, spec: &Self::Spec) -> Result<Self::State, Self::Error> {
        Ok(UserState {
            exists: true,
            username: spec.username.clone(),
            shell: spec.shell.clone(),
            home_dir: spec
                .home_dir
                .clone()
                .unwrap_or_else(|| format!("/home/{}", spec.username)),
            groups: spec.groups.clone(),
        })
    }

    fn dependencies(&self) -> Vec<Self::ID> {
        vec![] // No dependencies for this resource
    }

    fn id(&self) -> Self::ID {
        self.id.clone()
    }
}

// Implementation example:
impl UbuntuUser {
    pub fn new(username: String, shell: String, groups: Vec<String>) -> Self {
        Self {
            spec: UserSpec {
                username,
                shell,
                home_dir: None,
                groups,
            },
            id: "ubuntu-user".to_string(),
        }
    }
}
