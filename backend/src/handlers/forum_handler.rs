use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    models::{
        CreateForumReplyRequest, CreateForumThreadRequest, ForumReplyDto, ForumRoomDto,
        ForumThreadDto,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/forums/rooms",
    tag = "Forum Diskusi Wilayah & Minat",
    responses((status = 200, description = "Daftar ruang forum wilayah dan minat", body = Vec<ForumRoomDto>))
)]
pub async fn list_rooms(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<ForumRoomDto>>> {
    let items: Vec<ForumRoomDto> = sqlx::query_as(
        r#"
        SELECT r.id, r.name, r.slug, r.room_type, r.description, r.region_name,
               COUNT(t.id) AS threads_count
        FROM forum_rooms r
        LEFT JOIN forum_threads t ON t.room_id = r.id
        GROUP BY r.id
        ORDER BY r.room_type ASC, r.name ASC
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/forums/rooms/{room_id}/threads",
    tag = "Forum Diskusi Wilayah & Minat",
    params(("room_id" = String, Path, description = "ID Ruang Forum")),
    responses((status = 200, description = "Daftar topik diskusi", body = Vec<ForumThreadDto>))
)]
pub async fn list_threads(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(room_id): Path<String>,
) -> AppResult<Json<Vec<ForumThreadDto>>> {
    let items: Vec<ForumThreadDto> = sqlx::query_as(
        r#"
        SELECT t.id, t.room_id, t.author_id, u.full_name AS author_name, u.gender AS author_gender,
               t.title, t.content, t.replies_count, t.is_pinned, t.created_at, t.updated_at
        FROM forum_threads t
        JOIN users u ON u.id = t.author_id
        WHERE t.room_id = ?
        ORDER BY t.is_pinned DESC, t.updated_at DESC
        LIMIT 100
        "#,
    )
    .bind(&room_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/forums/rooms/{room_id}/threads",
    tag = "Forum Diskusi Wilayah & Minat",
    params(("room_id" = String, Path, description = "ID Ruang Forum")),
    request_body = CreateForumThreadRequest,
    responses((status = 201, description = "Topik diskusi dibuat", body = ForumThreadDto))
)]
pub async fn create_thread(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(room_id): Path<String>,
    Json(req): Json<CreateForumThreadRequest>,
) -> AppResult<(StatusCode, Json<ForumThreadDto>)> {
    if req.title.trim().is_empty() || req.content.trim().is_empty() {
        return Err(AppError::bad_request("Judul dan isi diskusi wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO forum_threads (id, room_id, author_id, title, content) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&room_id)
    .bind(&auth.id)
    .bind(req.title.trim())
    .bind(req.content.trim())
    .execute(&state.db)
    .await?;

    let item: ForumThreadDto = sqlx::query_as(
        r#"
        SELECT t.id, t.room_id, t.author_id, u.full_name AS author_name, u.gender AS author_gender,
               t.title, t.content, t.replies_count, t.is_pinned, t.created_at, t.updated_at
        FROM forum_threads t
        JOIN users u ON u.id = t.author_id
        WHERE t.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    get,
    path = "/api/v1/forums/threads/{thread_id}/replies",
    tag = "Forum Diskusi Wilayah & Minat",
    params(("thread_id" = String, Path, description = "ID Topik")),
    responses((status = 200, description = "Daftar balasan topik", body = Vec<ForumReplyDto>))
)]
pub async fn list_replies(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(thread_id): Path<String>,
) -> AppResult<Json<Vec<ForumReplyDto>>> {
    let items: Vec<ForumReplyDto> = sqlx::query_as(
        r#"
        SELECT fr.id, fr.thread_id, fr.author_id, u.full_name AS author_name,
               u.gender AS author_gender, fr.content, fr.created_at
        FROM forum_replies fr
        JOIN users u ON u.id = fr.author_id
        WHERE fr.thread_id = ?
        ORDER BY fr.created_at ASC
        "#,
    )
    .bind(&thread_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/forums/threads/{thread_id}/replies",
    tag = "Forum Diskusi Wilayah & Minat",
    params(("thread_id" = String, Path, description = "ID Topik")),
    request_body = CreateForumReplyRequest,
    responses((status = 201, description = "Balasan ditambahkan", body = ForumReplyDto))
)]
pub async fn create_reply(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(thread_id): Path<String>,
    Json(req): Json<CreateForumReplyRequest>,
) -> AppResult<(StatusCode, Json<ForumReplyDto>)> {
    if req.content.trim().is_empty() {
        return Err(AppError::bad_request("Balasan tidak boleh kosong"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO forum_replies (id, thread_id, author_id, content) VALUES (?, ?, ?, ?)")
        .bind(&id)
        .bind(&thread_id)
        .bind(&auth.id)
        .bind(req.content.trim())
        .execute(&state.db)
        .await?;

    sqlx::query(
        "UPDATE forum_threads SET replies_count = replies_count + 1, updated_at = datetime('now') WHERE id = ?",
    )
    .bind(&thread_id)
    .execute(&state.db)
    .await?;

    let item: ForumReplyDto = sqlx::query_as(
        r#"
        SELECT fr.id, fr.thread_id, fr.author_id, u.full_name AS author_name,
               u.gender AS author_gender, fr.content, fr.created_at
        FROM forum_replies fr
        JOIN users u ON u.id = fr.author_id
        WHERE fr.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}
