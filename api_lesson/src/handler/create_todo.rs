use crate::AppState;

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateTodoRequest {
    title: String,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct TodoCreated {
    id: i64,
    title: String,
}

pub async fn invoke(
    State(state): State<AppState>,
    Json(body): Json<CreateTodoRequest>,
) -> Result<Json<TodoCreated>, StatusCode> {
    let todo = sqlx::query_as::<_, TodoCreated>(
        "INSERT INTO todos (title) VALUES (?) RETURNING id, title",
    )
    .bind(&body.title)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(todo))
}
