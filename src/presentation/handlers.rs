use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::application::{dto::*, services::UserService};
use crate::error::Result;

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
}

#[derive(Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_limit")]
    pub limit: i32,
    #[serde(default)]
    pub offset: i32,
}

fn default_limit() -> i32 {
    10
}

/// Create a new user
pub async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>)> {
    let user = state
        .user_service
        .create_user(req.name, req.email, req.age)
        .await?;

    Ok((StatusCode::CREATED, Json(user.into())))
}

/// Get a user by ID
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>> {
    let user = state.user_service.get_user(id).await?;
    Ok(Json(user.into()))
}

/// List all users with pagination
pub async fn list_users(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<ListResponse<UserResponse>>> {
    let (users, total) = state
        .user_service
        .list_users(params.limit, params.offset)
        .await?;

    let page = (params.offset / params.limit) + 1;

    Ok(Json(ListResponse {
        data: users.into_iter().map(|u| u.into()).collect(),
        total,
        page,
        limit: params.limit,
    }))
}

/// Update a user
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>> {
    let user = state
        .user_service
        .update_user(id, req.name, req.email, req.age)
        .await?;

    Ok(Json(user.into()))
}

/// Delete a user
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    state.user_service.delete_user(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
