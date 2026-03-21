use crate::AppState;

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct UpdateTodoRequest {
    id: i64,
    title: String,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct TodoUpdated {
    id: i64,
    title: String,
}

pub async fn invoke(
    State(state): State<AppState>,
    Json(body): Json<UpdateTodoRequest>,
) -> Result<Json<TodoUpdated>, StatusCode> {
    let updated_todo = sqlx::query_as::<_, TodoUpdated>(
        "UPDATE todos SET title = ? WHERE id = ? RETURNING id, title",
    )
    .bind(&body.title)
    .bind(body.id)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(updated_todo))
}
