use std::sync::Arc;

mod application;
mod domain;
mod error;
mod infrastructure;
mod presentation;

use application::services::UserService;
use infrastructure::{
    database::{create_pool, run_migrations},
    postgres_repository::PostgresUserRepository,
};
use presentation::routes::create_routes;
use presentation::handlers::AppState;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenv::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("rust_crud_api=info".parse().unwrap()),
        )
        .with_target(true)
        .with_level(true)
        .init();

    // Get configuration from environment
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");
    let server_host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let server_port = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("SERVER_PORT must be a valid u16");

    // Create database pool
    let pool = create_pool(&database_url)
        .await
        .expect("Failed to create database pool");

    // Run migrations
    run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    tracing::info!("Database migrations completed successfully");

    // Initialize repository and service
    let repository = Arc::new(PostgresUserRepository::new(pool));
    let user_service = Arc::new(UserService::new(repository));

    // Create application state
    let app_state = AppState {
        user_service: user_service.clone(),
    };

    // Create routes
    let app = create_routes(app_state);

    // Create listener
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", server_host, server_port))
        .await
        .expect("Failed to bind to address");

    let addr = listener
        .local_addr()
        .expect("Failed to get local address");

    tracing::info!("Server listening on http://{}", addr);

    // Start server
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
