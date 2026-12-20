#[derive(Debug)]
pub struct Task {
    name: String,
    completed: bool
}

impl Task {
    pub fn new(name: &str) -> Self {
        Self {
            name: String::from(name),
            completed: false
        }
    }

    fn complete(&mut self) {
        self.completed = true;
    }

    fn status(&self) -> String {
        let status = if self.completed {"selesai"} else {"belum selesai"};
        format!("{} ({})", self.name, status)
    }

    fn print(&self) {
        let status = if self.completed {"selesai"} else {"belum selesai"};
        println!("{} ({})", self.name, status)
    }
}
