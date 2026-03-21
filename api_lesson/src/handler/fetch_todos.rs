use crate::AppState;

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct FetchTodosResponse {
    id: i64,
    title: String,
}

pub async fn invoke(
    State(state): State<AppState>,
) -> Result<Json<Vec<FetchTodosResponse>>, StatusCode> {
    let todos = sqlx::query_as::<_, FetchTodosResponse>("SELECT id, title FROM todos")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(todos))
}
