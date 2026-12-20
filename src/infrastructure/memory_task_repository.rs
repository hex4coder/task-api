use std::sync::Mutex;
use crate::application::repository::task::TaskRepository;
use crate::domain::Task;

pub struct MemoryTaskRepository {
    inner: Mutex<Inner>,
}

struct Inner {
    tasks: Vec<Task>,
    next_id: u32,
}

impl MemoryTaskRepository {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                tasks: Vec::new(),
                next_id: 1,
            }),
        }
    }
}

impl TaskRepository for MemoryTaskRepository {
    fn find_all(&self) -> Vec<Task> {
        self.inner.lock().unwrap().tasks.clone()
    }
    fn find_by_id(&self, id: u32) -> Option<Task> {
        self.inner.lock().unwrap().tasks.iter().find(|t| t.id == id).cloned()
    }
    fn save(&self, name: String) -> Task {
        let mut inner = self.inner.lock().unwrap();
        let task = Task::new(inner.next_id, name);
        inner.next_id += 1;
        inner.tasks.push(task.clone());
        task
       
    }
    fn update(&self, task: Task) -> bool {
        let mut inner = self.inner.lock().unwrap();
        match inner.tasks.iter_mut().find(|t| t.id == task.id) {
            Some(ada) => {
                *ada = task;
                true
            }
            None => false,
        }
    }
    fn delete(&self, id: u32) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let before = inner.tasks.len();
        inner.tasks.retain(|t| t.id != id);
        inner.tasks.len() < before
    }
}
