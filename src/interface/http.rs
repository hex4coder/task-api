use std::sync::Arc;
use axum::{Json, Router, extract::{Path, State}, http::StatusCode, routing::{get, post, patch}};

use crate::{application::{TaskError, TaskService}, domain::Task, interface::dto::{CreateTaskRequest, TaskResponse}};

pub type AppState = Arc<TaskService>;

pub fn router(service: AppState) -> Router {
    Router::new()
    .route("/tasks", get(list_tasks).post(create_task))
    .route("/tasks/{id}", get(get_by_id).patch(toggle_task).delete(delete_task))
    .with_state(service)
}

async fn list_tasks(State(service): State<AppState>) -> Json<Vec<TaskResponse>> {
    let tasks = service.list_tasks().into_iter().map(TaskResponse::from).collect();
    Json(tasks)
}

async fn get_by_id(State(service): State<AppState>, Path(id): Path<u32>) -> Result<Json<TaskResponse>, StatusCode> {
    service.get_task_by_id(id).map(|task| Json(TaskResponse::from(task))).map_err(|e| match e {
        TaskError::NotFound => StatusCode::NOT_FOUND
    })
}

async fn create_task(State(service): State<AppState>, Json(payload): Json<CreateTaskRequest>) -> (StatusCode, Json<TaskResponse>) {
    let task = service.create_task(payload.name);
    (StatusCode::CREATED, Json(TaskResponse::from(task)))
}

async fn toggle_task(
    State(service): State<AppState>,
    Path(id): Path<u32>
) -> Result<Json<TaskResponse>, StatusCode> {
    service.toggle_task(id).map(|task| Json(TaskResponse::from(task))).map_err(|e| match e {
        TaskError::NotFound => StatusCode::NOT_FOUND
    })
}

async fn delete_task(State(service): State<AppState>, Path(id): Path<u32>) -> StatusCode {
    match service.delete_task(id) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(TaskError::NotFound) => StatusCode::NOT_FOUND,
    }
}