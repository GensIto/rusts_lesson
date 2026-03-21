use crate::AppState;

use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct DeleteTodoRequest {
    id: i64,
}

pub async fn invoke(
    State(state): State<AppState>,
    Json(body): Json<DeleteTodoRequest>,
) -> Result<StatusCode, StatusCode> {
    sqlx::query("DELETE FROM todos WHERE id = ?")
        .bind(body.id)
        .execute(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}
