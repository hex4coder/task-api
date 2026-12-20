#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: u32,
    pub name: String,
    pub completed: bool
}

impl Task {
    pub fn new(id: u32, name: String) -> Self {
        Self {
            id,
            name,
            completed: false
        }
    }

    pub fn toggle(&mut self) {
        self.completed = !self.completed;
    }

    pub fn complete(&mut self) {
        self.completed = true;
    }

    // pub fn status(&self) -> String {
    //     let status = if self.completed {"selesai"} else {"belum selesai"};
    //     format!("{} ({})", self.name, status)
    // }

    // pub fn print(&self) {
    //     let status = if self.completed {"selesai"} else {"belum selesai"};
    //     println!("{} ({})", self.name, status)
    // }
}
