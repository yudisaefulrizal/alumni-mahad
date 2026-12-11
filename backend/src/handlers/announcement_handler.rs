use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    models::{AnnouncementDto, CreateAnnouncementRequest},
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct AnnouncementQuery {
    pub category: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/announcements",
    tag = "Kabar Ma'had, Prestasi & Berita Duka",
    params(AnnouncementQuery),
    responses((status = 200, description = "Daftar kabar resmi Ma'had, prestasi, dan berita duka", body = Vec<AnnouncementDto>))
)]
pub async fn list_announcements(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<AnnouncementQuery>,
) -> AppResult<Json<Vec<AnnouncementDto>>> {
    let items: Vec<AnnouncementDto> = sqlx::query_as(
        r#"
        SELECT a.id, a.author_id, u.full_name AS author_name, a.category, a.title,
               a.summary, a.content, a.related_alumni_id, a.is_pinned, a.published_at
        FROM announcements a
        JOIN users u ON u.id = a.author_id
        WHERE (? IS NULL OR a.category = ?)
        ORDER BY a.is_pinned DESC, a.published_at DESC
        LIMIT 100
        "#,
    )
    .bind(query.category.as_deref())
    .bind(query.category.as_deref())
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/announcements",
    tag = "Kabar Ma'had, Prestasi & Berita Duka",
    request_body = CreateAnnouncementRequest,
    responses((status = 201, description = "Kabar dipublikasikan", body = AnnouncementDto))
)]
pub async fn create_announcement(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateAnnouncementRequest>,
) -> AppResult<(StatusCode, Json<AnnouncementDto>)> {
    if !auth.is_coordinator_or_admin() {
        return Err(AppError::forbidden(
            "Hanya admin Ma'had atau koordinator angkatan yang dapat menerbitkan kabar resmi",
        ));
    }
    if req.title.trim().is_empty() || req.content.trim().is_empty() {
        return Err(AppError::bad_request("Judul dan isi kabar wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO announcements (id, author_id, category, title, summary, content, related_alumni_id, is_pinned)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.category.trim())
    .bind(req.title.trim())
    .bind(req.summary.trim())
    .bind(req.content.trim())
    .bind(req.related_alumni_id.as_deref())
    .bind(if req.is_pinned.unwrap_or(false) { 1 } else { 0 })
    .execute(&state.db)
    .await?;

    let item: AnnouncementDto = sqlx::query_as(
        r#"
        SELECT a.id, a.author_id, u.full_name AS author_name, a.category, a.title,
               a.summary, a.content, a.related_alumni_id, a.is_pinned, a.published_at
        FROM announcements a
        JOIN users u ON u.id = a.author_id
        WHERE a.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}
