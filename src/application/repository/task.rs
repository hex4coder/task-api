use crate::domain::Task;

pub trait TaskRepository: Send + Sync {
    fn find_all(&self) -> Vec<Task>;
    fn find_by_id(&self, id: u32) -> Option<Task>;
    fn save(&self, name: String) -> Task;
    fn update(&self, task: Task) -> bool;
    fn delete(&self, id: u32) -> bool;
}