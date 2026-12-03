use async_trait::async_trait;
use petgraph::graph::NodeIndex;
use petgraph::{algo::toposort, Graph};
use serde::{Deserialize, Serialize};
use ssh2::Session;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::sync::Arc;
use tokio::sync::Mutex;

// Base Resource trait (similar to before)
#[async_trait]
trait Resource: Send + Sync {
    type Error: Error + Send + Sync;

    async fn reconcile(&self) -> Result<(), Self::Error>;
    async fn current_state(&self) -> Result<bool, Self::Error>;

    // New method to get dependencies
    fn dependencies(&self) -> Vec<String>;
    // Unique identifier for the resource
    fn id(&self) -> String;
}

// Represents the desired state of a user
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct UserSpec {
    username: String,
    shell: String,
    groups: Vec<String>,
    ssh_key: Option<String>,
}

// Represents the current state of a user on the system
#[derive(Debug, Clone, PartialEq)]
pub struct UserState {
    exists: bool,
    username: String,
    shell: String,
    groups: Vec<String>,
    ssh_key: Option<String>,
}

#[derive(Debug)]
pub enum UserError {
    UserNotFound(String),
    SshError(String),
    CommandFailed(String),
    ParseError(String),
}

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            UserError::UserNotFound(user) => write!(f, "User not found: {}", user),
            UserError::SshError(err) => write!(f, "SSH error: {}", err),
            UserError::CommandFailed(err) => write!(f, "Command failed: {}", err),
            UserError::ParseError(err) => write!(f, "Parse error: {}", err),
        }
    }
}

impl Error for UserError {}

pub struct UbuntuUser {
    spec: UserSpec,
    ssh: Session,
}

#[async_trait]
impl Resource for UbuntuUser {
    type Spec = UserSpec;
    type State = UserState;
    type Error = UserError;

    async fn current_state(&self) -> Result<Self::State, Self::Error> {
        let username = &self.spec.username;

        // Check if user exists and get their details
        let output = self
            .exec_command(&format!("getent passwd {}", username))
            .map_err(|e| UserError::CommandFailed(e.to_string()))?;

        if output.is_empty() {
            return Ok(UserState {
                exists: false,
                username: username.clone(),
                shell: String::new(),
                groups: vec![],
                ssh_key: None,
            });
        }

        // Get user's shell
        let shell = self
            .exec_command(&format!("getent passwd {} | cut -d: -f7", username))
            .map_err(|e| UserError::CommandFailed(e.to_string()))?;

        // Get user's groups
        let groups = self
            .exec_command(&format!("groups {}", username))
            .map_err(|e| UserError::CommandFailed(e.to_string()))?;
        let groups: Vec<String> = groups
            .split(':')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .map(String::from)
            .collect();

        // Get SSH key if it exists
        let ssh_key = self
            .exec_command(&format!("cat /home/{}/.ssh/authorized_keys", username))
            .ok();

        Ok(UserState {
            exists: true,
            username: username.clone(),
            shell: shell.trim().to_string(),
            groups,
            ssh_key,
        })
    }

    async fn reconcile(&self) -> Result<(), Self::Error> {
        let current = self.current_state().await?;

        if !current.exists {
            // Create user
            self.exec_command(&format!(
                "useradd -m -s {} {}",
                self.spec.shell, self.spec.username
            ))
            .map_err(|e| UserError::CommandFailed(e.to_string()))?;
        }

        // Update shell if different
        if current.shell != self.spec.shell {
            self.exec_command(&format!(
                "chsh -s {} {}",
                self.spec.shell, self.spec.username
            ))
            .map_err(|e| UserError::CommandFailed(e.to_string()))?;
        }

        // Update groups
        let groups_to_add: Vec<_> = self
            .spec
            .groups
            .iter()
            .filter(|g| !current.groups.contains(&g.to_string()))
            .collect();

        if !groups_to_add.is_empty() {
            self.exec_command(&format!(
                "usermod -a -G {} {}",
                groups_to_add.join(","),
                self.spec.username
            ))
            .map_err(|e| UserError::CommandFailed(e.to_string()))?;
        }

        // Update SSH key if specified
        if let Some(ssh_key) = &self.spec.ssh_key {
            if current.ssh_key.as_ref() != Some(ssh_key) {
                self.exec_command(&format!(
                    "mkdir -p /home/{}/.ssh && echo '{}' > /home/{}/.ssh/authorized_keys \
                     && chown -R {} /home/{}/.ssh && chmod 700 /home/{}/.ssh \
                     && chmod 600 /home/{}/.ssh/authorized_keys",
                    self.spec.username,
                    ssh_key,
                    self.spec.username,
                    self.spec.username,
                    self.spec.username,
                    self.spec.username,
                    self.spec.username
                ))
                .map_err(|e| UserError::CommandFailed(e.to_string()))?;
            }
        }

        Ok(())
    }

    fn dependencies(&self) -> Vec<String> {
        self.deps.clone()
    }

    fn id(&self) -> String {
        format!("user:{}", self.name)
    }
}

impl UbuntuUser {
    // Helper function to execute commands over SSH
    fn exec_command(&self, command: &str) -> Result<String, UserError> {
        let mut channel = self
            .ssh
            .channel_session()
            .map_err(|e| UserError::SshError(e.to_string()))?;

        channel
            .exec(command)
            .map_err(|e| UserError::SshError(e.to_string()))?;

        let mut output = String::new();
        channel
            .read_to_string(&mut output)
            .map_err(|e| UserError::SshError(e.to_string()))?;

        let exit_status = channel
            .exit_status()
            .map_err(|e| UserError::SshError(e.to_string()))?;

        if exit_status != 0 {
            return Err(UserError::CommandFailed(format!(
                "Command '{}' failed with status {}",
                command, exit_status
            )));
        }

        Ok(output.trim().to_string())
    }
}

#[derive(Debug)]
enum SchedulerError {
    CyclicDependency(String),
    ResourceNotFound(String),
    ReconciliationFailed(String),
    DependencyFailed(String),
}

impl fmt::Display for SchedulerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::CyclicDependency(msg) => write!(f, "Cyclic dependency detected: {}", msg),
            Self::ResourceNotFound(id) => write!(f, "Resource not found: {}", id),
            Self::ReconciliationFailed(msg) => write!(f, "Reconciliation failed: {}", msg),
            Self::DependencyFailed(msg) => write!(f, "Dependency failed: {}", msg),
        }
    }
}

impl Error for SchedulerError {}

struct ResourceScheduler {
    resources: HashMap<String, Arc<dyn Resource>>,
    dependency_graph: Graph<String, ()>,
    node_indices: HashMap<String, NodeIndex>,
    reconciliation_status: Arc<Mutex<HashMap<String, bool>>>,
}

impl ResourceScheduler {
    fn new() -> Self {
        Self {
            resources: HashMap::new(),
            dependency_graph: Graph::new(),
            node_indices: HashMap::new(),
            reconciliation_status: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn add_resource(&mut self, resource: Arc<dyn Resource>) {
        let id = resource.id();
        let node_idx = self.dependency_graph.add_node(id.clone());
        self.node_indices.insert(id.clone(), node_idx);
        self.resources.insert(id, resource);
    }

    fn build_dependency_graph(&mut self) -> Result<(), SchedulerError> {
        // Clear existing edges
        self.dependency_graph.clear_edges();

        // Add edges for dependencies
        let mut edges_to_add = Vec::new();
        for resource in self.resources.values() {
            let dependent_id = resource.id();
            let dependent_idx = self.node_indices[&dependent_id];

            for dependency_id in resource.dependencies() {
                if let Some(&dependency_idx) = self.node_indices.get(&dependency_id) {
                    edges_to_add.push((dependency_idx, dependent_idx));
                } else {
                    return Err(SchedulerError::ResourceNotFound(dependency_id));
                }
            }
        }

        // Add all edges
        for (from, to) in edges_to_add {
            self.dependency_graph.add_edge(from, to, ());
        }

        // Check for cycles
        if toposort(&self.dependency_graph, None).is_err() {
            return Err(SchedulerError::CyclicDependency(
                "Cyclic dependency detected in resource graph".to_string(),
            ));
        }

        Ok(())
    }

    async fn reconcile_all(&self) -> Result<(), SchedulerError> {
        // Get topological sort of resources
        let order = toposort(&self.dependency_graph, None).map_err(|_| {
            SchedulerError::CyclicDependency("Cycle detected during reconciliation".to_string())
        })?;

        // Create reconciliation tasks for each level of dependencies
        let mut current_level = HashSet::new();
        let mut next_level = HashSet::new();

        for node_idx in order {
            let resource_id = self.dependency_graph[node_idx].clone();

            // Check if all dependencies are reconciled
            let resource = self
                .resources
                .get(&resource_id)
                .ok_or_else(|| SchedulerError::ResourceNotFound(resource_id.clone()))?;

            let deps_ready = {
                let status = self.reconciliation_status.lock().await;
                resource
                    .dependencies()
                    .iter()
                    .all(|dep_id| status.get(dep_id) == Some(&true))
            };

            if deps_ready {
                current_level.insert(resource_id);
            } else {
                next_level.insert(resource_id);
            }

            // If we have a batch of resources ready or this is the last resource
            if !current_level.is_empty()
                && (next_level.is_empty() || node_idx == order.last().unwrap())
            {
                let futures: Vec<_> = current_level
                    .iter()
                    .map(|id| self.reconcile_resource(id.clone()))
                    .collect();

                // Reconcile current level in parallel
                futures::future::try_join_all(futures)
                    .await
                    .map_err(|e| SchedulerError::ReconciliationFailed(e.to_string()))?;

                // Move next level to current
                current_level = next_level.drain().collect();
            }
        }

        Ok(())
    }

    async fn reconcile_resource(&self, resource_id: String) -> Result<(), SchedulerError> {
        let resource = self
            .resources
            .get(&resource_id)
            .ok_or_else(|| SchedulerError::ResourceNotFound(resource_id.clone()))?;

        // Check dependencies
        for dep_id in resource.dependencies() {
            let status = self.reconciliation_status.lock().await;
            if status.get(&dep_id) != Some(&true) {
                return Err(SchedulerError::DependencyFailed(format!(
                    "Dependency {} not ready for {}",
                    dep_id, resource_id
                )));
            }
        }

        // Perform reconciliation
        resource
            .reconcile()
            .await
            .map_err(|e| SchedulerError::ReconciliationFailed(e.to_string()))?;

        // Update status
        let mut status = self.reconciliation_status.lock().await;
        status.insert(resource_id, true);

        Ok(())
    }
}

// Example usage with Ubuntu user and group resources
#[derive(Clone)]
struct UbuntuGroup {
    name: String,
    deps: Vec<String>,
}

#[async_trait]
impl Resource for UbuntuGroup {
    type Error = Box<dyn Error + Send + Sync>;

    async fn reconcile(&self) -> Result<(), Self::Error> {
        // Implementation for group reconciliation
        Ok(())
    }

    async fn current_state(&self) -> Result<bool, Self::Error> {
        // Check if group exists and is correctly configured
        Ok(true)
    }

    fn dependencies(&self) -> Vec<String> {
        self.deps.clone()
    }

    fn id(&self) -> String {
        format!("group:{}", self.name)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut scheduler = ResourceScheduler::new();

    // Add resources with dependencies
    let docker_group = Arc::new(UbuntuGroup {
        name: "docker".to_string(),
        deps: vec![],
    });

    let sudo_group = Arc::new(UbuntuGroup {
        name: "sudo".to_string(),
        deps: vec![],
    });

    let user = Arc::new(UbuntuUser {
        spec: UserSpec {
            username: "testuser".to_string(),
            shell: "/bin/bash".to_string(),
            groups: vec!["docker".to_string(), "sudo".to_string()],
            ssh_key: None,
        },
        deps: vec!["group:docker".to_string(), "group:sudo".to_string()],
        ssh: create_ssh_session()?,
    });

    scheduler.add_resource(docker_group);
    scheduler.add_resource(sudo_group);
    scheduler.add_resource(user);

    // Build dependency graph and reconcile
    scheduler.build_dependency_graph()?;
    scheduler.reconcile_all().await?;

    Ok(())
}
