use crate::resource::Resource;
use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::time::Duration;
use tokio::time;

pub struct ResourceReconciler<ID, E, S, SP> {
    resources: Vec<Box<dyn Resource<ID = ID, Error = E, State = S, Spec = SP>>>,
}

impl<ID, E, S, SP> ResourceReconciler<ID, E, S, SP>
where
    ID: Display + Eq + Hash + Clone,
    E: Error + Send + Sync,
    S: Send + Sync + PartialEq + Debug,
    SP: Send + Sync + Clone + Debug,
{
    pub fn new() -> Self {
        Self {
            resources: Vec::new(),
        }
    }

    pub fn add_resource<R>(&mut self, resource: R)
    where
        R: Resource<ID = ID, Error = E, State = S, Spec = SP> + 'static,
    {
        self.resources.push(Box::new(resource));
    }

    pub async fn reconcile_all(&self, specs: &HashMap<ID, SP>) -> Result<(), E> {
        loop {
            let mut completed: HashMap<ID, Option<E>> = HashMap::new();

            for resource in &self.resources {
                let id = resource.id();
                let spec = specs.get(&id);
                if let Some(spec) = spec {
                    for dep in resource.dependencies() {
                        if let Some(error) = completed.get(&dep) {
                            if error.is_some() {
                                continue;
                            }
                        }
                    }

                    match self.reconcile_resource(resource.as_ref(), spec).await {
                        Ok(()) => completed.insert(id, None),
                        Err(e) => completed.insert(id, Some(e)),
                    };
                }
            }

            time::sleep(Duration::from_secs(30)).await;
        }
    }

    async fn reconcile_resource(
        &self,
        resource: &dyn Resource<ID = ID, Error = E, State = S, Spec = SP>,
        spec: &SP,
    ) -> Result<(), E> {
        let current = resource.current_state().await?;
        let desired = resource.desired_state().await?;

        if current != desired {
            resource.reconcile(spec).await?;
        }

        Ok(())
    }
}
