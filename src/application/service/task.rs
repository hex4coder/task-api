use std::sync::Arc;

use crate::application::repository::TaskRepository;
use crate::domain::Task;

#[derive(Debug)]
pub enum TaskError {
    NotFound
}

pub struct TaskService {
    repo: Arc<dyn TaskRepository>,
}

impl TaskService {
    pub fn new(repo: Arc<dyn TaskRepository>) -> Self {
        Self {repo}
    }

    pub fn list_tasks(&self) -> Vec<Task> {
        self.repo.find_all()
    }

    pub fn create_task(&self, name: String) -> Task {
        self.repo.save(name)
    }

    pub fn toggle_task(&self, id: u32) -> Result<Task, TaskError> {
        let mut task = self.repo.find_by_id(id).ok_or(TaskError::NotFound)?;
        task.toggle();
        self.repo.update(task.clone());
        Ok(task)
    }

    pub fn delete_task(&self, id: u32) -> Result<(), TaskError> {
        if self.repo.delete(id) {
            Ok(())
        } else {
            Err(TaskError::NotFound)
        }
    }

    pub fn get_task_by_id(&self, id: u32) -> Result<Task, TaskError> {
        let task = self.repo.find_by_id(id).ok_or(TaskError::NotFound)?;
        Ok(task)
    }
}