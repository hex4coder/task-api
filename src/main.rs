mod domain;
use domain::task::Task;

fn main() {


    let mut tasks : Vec<Task> = vec![
        Task::new("belajar"),
        Task::new("ngoding"),
        Task::new("sholat")
    ];
    
    dbg!(tasks);
}
