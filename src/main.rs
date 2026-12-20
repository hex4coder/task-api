use std::sync::Arc;

use crate::{application::TaskService, infrastructure::MemoryTaskRepository};

mod application;
mod domain;
mod infrastructure;
mod interface;


#[tokio::main]
async fn main() {
    // buat storage
    let repo = Arc::new(MemoryTaskRepository::new());

    let srv = Arc::new(TaskService::new(repo));

    let app = interface::http::router(srv);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:9000").await.unwrap();

    println!("Server berjalan pada http://0.0.0.0:9000");
    axum::serve(listener, app).await.unwrap();
}
