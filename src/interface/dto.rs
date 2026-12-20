use crate::domain::Task;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize)]
pub struct TaskResponse {
    pub id: u32,
    pub name: String,
    pub completed: bool,
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            name: task.name,
            completed: task.completed,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub name: String,
}