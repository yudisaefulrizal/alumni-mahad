use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    models::{
        ApiMessage, CreateCommentRequest, CreatePostRequest, PostCommentDto, PostDto,
        ReportPostRequest, ReportPostResponse,
    },
    privacy::ensure_same_gender_interaction,
};

async fn ensure_post_same_gender(
    pool: &sqlx::SqlitePool,
    post_id: &str,
    viewer_gender: &str,
) -> AppResult<String> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT p.author_id, u.gender FROM posts p JOIN users u ON u.id = p.author_id WHERE p.id = ?",
    )
    .bind(post_id)
    .fetch_optional(pool)
    .await?;

    let (author_id, author_gender) =
        row.ok_or_else(|| AppError::not_found("Kiriman tidak ditemukan"))?;

    ensure_same_gender_interaction(viewer_gender, &author_gender, "akses kiriman linimasa")?;
    Ok(author_id)
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct FeedQuery {
    pub category: Option<String>,
    pub limit: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/api/v1/feed",
    tag = "Linimasa Kabar & Wawasan",
    params(FeedQuery),
    responses((status = 200, description = "Daftar kiriman linimasa", body = Vec<PostDto>))
)]
pub async fn list_posts(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<FeedQuery>,
) -> AppResult<Json<Vec<PostDto>>> {
    let limit = query.limit.unwrap_or(30).clamp(1, 100);
    let posts: Vec<PostDto> = sqlx::query_as(
        r#"
        SELECT p.id, p.author_id, u.full_name AS author_name, u.gender AS author_gender,
               u.avatar_url AS author_avatar_url,
               u.graduation_year AS author_graduation_year, u.headline AS author_headline,
               p.category, p.title, p.content, p.image_url, p.tags,
               p.likes_count, p.comments_count, p.reports_count,
               EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = ?) AS liked_by_me,
               EXISTS(SELECT 1 FROM post_reports pr WHERE pr.post_id = p.id AND pr.user_id = ?) AS reported_by_me,
               p.created_at
        FROM posts p
        JOIN users u ON u.id = p.author_id
        WHERE u.gender = ?
          AND (? IS NULL OR p.category = ?)
        ORDER BY p.created_at DESC
        LIMIT ?
        "#,
    )
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.gender)
    .bind(query.category.as_deref())
    .bind(query.category.as_deref())
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(posts))
}

#[utoipa::path(
    post,
    path = "/api/v1/feed",
    tag = "Linimasa Kabar & Wawasan",
    request_body = CreatePostRequest,
    responses((status = 201, description = "Kiriman dipublikasikan", body = PostDto))
)]
pub async fn create_post(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreatePostRequest>,
) -> AppResult<(StatusCode, Json<PostDto>)> {
    if req.title.trim().is_empty() || req.content.trim().is_empty() {
        return Err(AppError::bad_request("Judul dan isi tulisan wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO posts (id, author_id, category, title, content, image_url, tags) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.category.trim())
    .bind(req.title.trim())
    .bind(req.content.trim())
    .bind(req.image_url.as_deref().unwrap_or("").trim())
    .bind(req.tags.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    let post: PostDto = sqlx::query_as(
        r#"
        SELECT p.id, p.author_id, u.full_name AS author_name, u.gender AS author_gender,
               u.avatar_url AS author_avatar_url,
               u.graduation_year AS author_graduation_year, u.headline AS author_headline,
               p.category, p.title, p.content, p.image_url, p.tags,
               p.likes_count, p.comments_count, p.reports_count, 0 AS liked_by_me, 0 AS reported_by_me, p.created_at
        FROM posts p
        JOIN users u ON u.id = p.author_id
        WHERE p.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(post)))
}

#[utoipa::path(
    post,
    path = "/api/v1/feed/{id}/like",
    tag = "Linimasa Kabar & Wawasan",
    params(("id" = String, Path, description = "ID Post")),
    responses((status = 200, description = "Toggle apresiasi post", body = ApiMessage))
)]
pub async fn toggle_like_post(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<ApiMessage>> {
    ensure_post_same_gender(&state.db, &id, &auth.gender).await?;

    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT 1 FROM post_likes WHERE post_id = ? AND user_id = ?")
            .bind(&id)
            .bind(&auth.id)
            .fetch_optional(&state.db)
            .await?;

    let msg = if exists.is_some() {
        sqlx::query("DELETE FROM post_likes WHERE post_id = ? AND user_id = ?")
            .bind(&id)
            .bind(&auth.id)
            .execute(&state.db)
            .await?;
        sqlx::query("UPDATE posts SET likes_count = MAX(0, likes_count - 1) WHERE id = ?")
            .bind(&id)
            .execute(&state.db)
            .await?;
        "Apresiasi dibatalkan"
    } else {
        sqlx::query("INSERT INTO post_likes (post_id, user_id) VALUES (?, ?)")
            .bind(&id)
            .bind(&auth.id)
            .execute(&state.db)
            .await?;
        sqlx::query("UPDATE posts SET likes_count = likes_count + 1 WHERE id = ?")
            .bind(&id)
            .execute(&state.db)
            .await?;
        "Apresiasi diberikan"
    };

    Ok(Json(ApiMessage {
        message: msg.to_string(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/feed/{id}/comments",
    tag = "Linimasa Kabar & Wawasan",
    params(("id" = String, Path, description = "ID Post")),
    responses((status = 200, description = "Daftar komentar", body = Vec<PostCommentDto>))
)]
pub async fn list_comments(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<PostCommentDto>>> {
    ensure_post_same_gender(&state.db, &id, &auth.gender).await?;

    let comments: Vec<PostCommentDto> = sqlx::query_as(
        r#"
        SELECT c.id, c.post_id, c.author_id, u.full_name AS author_name,
               u.gender AS author_gender, c.content, c.created_at
        FROM post_comments c
        JOIN users u ON u.id = c.author_id
        WHERE c.post_id = ? AND u.gender = ?
        ORDER BY c.created_at ASC
        "#,
    )
    .bind(&id)
    .bind(&auth.gender)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(comments))
}

#[utoipa::path(
    post,
    path = "/api/v1/feed/{id}/comments",
    tag = "Linimasa Kabar & Wawasan",
    params(("id" = String, Path, description = "ID Post")),
    request_body = CreateCommentRequest,
    responses((status = 201, description = "Komentar ditambahkan", body = PostCommentDto))
)]
pub async fn create_comment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<CreateCommentRequest>,
) -> AppResult<(StatusCode, Json<PostCommentDto>)> {
    if req.content.trim().is_empty() {
        return Err(AppError::bad_request("Komentar tidak boleh kosong"));
    }
    ensure_post_same_gender(&state.db, &id, &auth.gender).await?;
    let comment_id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO post_comments (id, post_id, author_id, content) VALUES (?, ?, ?, ?)")
        .bind(&comment_id)
        .bind(&id)
        .bind(&auth.id)
        .bind(req.content.trim())
        .execute(&state.db)
        .await?;

    sqlx::query("UPDATE posts SET comments_count = comments_count + 1 WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;

    let item: PostCommentDto = sqlx::query_as(
        r#"
        SELECT c.id, c.post_id, c.author_id, u.full_name AS author_name,
               u.gender AS author_gender, c.content, c.created_at
        FROM post_comments c
        JOIN users u ON u.id = c.author_id
        WHERE c.id = ?
        "#,
    )
    .bind(&comment_id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/feed/{id}/report",
    tag = "Linimasa Kabar & Wawasan",
    params(("id" = String, Path, description = "ID Post")),
    request_body = ReportPostRequest,
    responses((status = 200, description = "Laporan dicatat; kiriman dihapus otomatis jika > 3 laporan", body = ReportPostResponse))
)]
pub async fn report_post(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<ReportPostRequest>,
) -> AppResult<Json<ReportPostResponse>> {
    let author_id = ensure_post_same_gender(&state.db, &id, &auth.gender).await?;
    if author_id == auth.id {
        return Err(AppError::bad_request(
            "Tidak dapat melaporkan kiriman sendiri",
        ));
    }

    let already: Option<(i64,)> =
        sqlx::query_as("SELECT 1 FROM post_reports WHERE post_id = ? AND user_id = ?")
            .bind(&id)
            .bind(&auth.id)
            .fetch_optional(&state.db)
            .await?;

    if already.is_some() {
        return Err(AppError::conflict("Anda sudah melaporkan kiriman ini"));
    }

    sqlx::query("INSERT INTO post_reports (post_id, user_id, reason) VALUES (?, ?, ?)")
        .bind(&id)
        .bind(&auth.id)
        .bind(req.reason.as_deref().unwrap_or("").trim())
        .execute(&state.db)
        .await?;

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM post_reports WHERE post_id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    if count.0 > 3 {
        sqlx::query("DELETE FROM posts WHERE id = ?")
            .bind(&id)
            .execute(&state.db)
            .await?;

        return Ok(Json(ReportPostResponse {
            message: "Kiriman telah dihapus otomatis karena melebihi 3 laporan".to_string(),
            deleted: true,
            reports_count: count.0,
        }));
    }

    sqlx::query("UPDATE posts SET reports_count = ? WHERE id = ?")
        .bind(count.0)
        .bind(&id)
        .execute(&state.db)
        .await?;

    Ok(Json(ReportPostResponse {
        message: "Laporan berhasil dikirim".to_string(),
        deleted: false,
        reports_count: count.0,
    }))
}
