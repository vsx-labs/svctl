use async_trait::async_trait;
use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;

// Base Resource trait
#[async_trait]
pub trait Resource: Send + Sync {
    type Spec: Send + Sync + Clone;
    type State: Send + Sync + PartialEq;
    type Error: Error + Send + Sync;
    type ID: Display + Eq + Hash + Clone;

    fn id(&self) -> Self::ID;
    fn dependencies(&self) -> Vec<Self::ID>;

    async fn reconcile(&self, spec: &Self::Spec) -> Result<(), Self::Error>;
    async fn current_state(&self) -> Result<Self::State, Self::Error>;
    async fn desired_state(&self) -> Result<Self::State, Self::Error>;

    async fn update_status(&self, status: ResourceStatus) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResourceStatus {
    Pending,
    Reconciling,
    Ready,
    Failed(String),
}
