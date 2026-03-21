use axum::{
    Router,
    routing::{get, post},
};
use sqlx::sqlite::SqlitePool;

mod handler;

#[derive(Clone)]
pub struct AppState {
    pool: SqlitePool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:./api_lesson.db?mode=rwc".into());

    let pool = SqlitePool::connect(&database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let state = AppState { pool };
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route(
            "/todos",
            post(handler::create_todo::invoke)
                .put(handler::update_todo::invoke)
                .delete(handler::delete_todo::invoke)
                .get(handler::fetch_todos::invoke),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    println!("listening on http://{}", listener.local_addr()?);

    axum::serve(listener, app).await?;
    Ok(())
}
