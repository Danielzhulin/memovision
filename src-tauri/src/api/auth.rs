use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;

use crate::api::AppState;
use crate::auth::{generate_token, hash_password, verify_password, AuthUser};
use crate::db::queries;
use crate::models::{AuthResponse, LoginRequest, RegisterRequest, User, UserResponse};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(get_current_user))
}

/// Register a new user
async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    // Validate input
    if payload.username.len() < 3 || payload.username.len() > 20 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Username must be between 3 and 20 characters".to_string(),
        ));
    }

    if !payload.username.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err((
            StatusCode::BAD_REQUEST,
            "Username can only contain letters, numbers, and underscores".to_string(),
        ));
    }

    if payload.email.len() > 254 || !payload.email.contains('@') {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid email address".to_string(),
        ));
    }

    if payload.password.len() < 8 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Password must be at least 8 characters".to_string(),
        ));
    }

    // Check password complexity (at least 1 uppercase, 1 lowercase, 1 number)
    let has_upper = payload.password.chars().any(|c| c.is_uppercase());
    let has_lower = payload.password.chars().any(|c| c.is_lowercase());
    let has_digit = payload.password.chars().any(|c| c.is_numeric());

    if !has_upper || !has_lower || !has_digit {
        return Err((
            StatusCode::BAD_REQUEST,
            "Password must contain at least one uppercase letter, one lowercase letter, and one number".to_string(),
        ));
    }

    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    // Check if username already exists
    if let Ok(Some(_)) = queries::get_user_by_username(&conn, &payload.username) {
        return Err((
            StatusCode::CONFLICT,
            "Username already exists".to_string(),
        ));
    }

    // Check if email already exists
    if let Ok(Some(_)) = queries::get_user_by_email(&conn, &payload.email) {
        return Err((
            StatusCode::CONFLICT,
            "Email already exists".to_string(),
        ));
    }

    // Hash password
    let password_hash = hash_password(&payload.password).map_err(|e| {
        tracing::error!("Failed to hash password: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to process password".to_string(),
        )
    })?;

    // Create user
    let now = Utc::now().timestamp();
    let user = User {
        id: None,
        username: payload.username.clone(),
        email: payload.email.clone(),
        password_hash,
        created_at: now,
        updated_at: now,
    };

    let user_id = queries::insert_user(&conn, &user).map_err(|e| {
        tracing::error!("Failed to insert user: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create user".to_string(),
        )
    })?;

    // Generate JWT token
    let token = generate_token(user_id, &payload.username).map_err(|e| {
        tracing::error!("Failed to generate token: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to generate authentication token".to_string(),
        )
    })?;

    tracing::info!("User registered successfully: {} (ID: {})", payload.username, user_id);

    let user_response = UserResponse {
        id: user_id,
        username: payload.username,
        email: payload.email,
        created_at: now,
    };

    Ok(Json(AuthResponse {
        token,
        user: user_response,
    }))
}

/// Login a user
async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    // Find user by username or email
    let user = queries::get_user_by_username_or_email(&conn, &payload.username)
        .map_err(|e| {
            tracing::error!("Database error during login: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Authentication failed".to_string(),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                "Invalid username or password".to_string(),
            )
        })?;

    // Verify password
    let is_valid = verify_password(&payload.password, &user.password_hash).map_err(|e| {
        tracing::error!("Failed to verify password: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Authentication failed".to_string(),
        )
    })?;

    if !is_valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Invalid username or password".to_string(),
        ));
    }

    let user_id = user.id.unwrap();

    // Generate JWT token
    let token = generate_token(user_id, &user.username).map_err(|e| {
        tracing::error!("Failed to generate token: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Authentication failed".to_string(),
        )
    })?;

    tracing::info!("User logged in successfully: {} (ID: {})", user.username, user_id);

    let user_response = UserResponse {
        id: user_id,
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    };

    Ok(Json(AuthResponse {
        token,
        user: user_response,
    }))
}

/// Get current user information (requires authentication)
async fn get_current_user(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<UserResponse>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    let user = queries::get_user_by_id(&conn, auth.user_id)
        .map_err(|e| {
            tracing::error!("Failed to get user: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to get user information".to_string(),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                "User not found".to_string(),
            )
        })?;

    Ok(Json(user.into()))
}
