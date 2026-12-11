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
        ApiMessage, ConnectionDto, CreateConnectionRequest, EndorseSkillRequest,
        RespondConnectionRequest,
    },
    privacy::ensure_same_gender_interaction,
};

#[utoipa::path(
    get,
    path = "/api/v1/network/connections",
    tag = "Jejaring Koneksi & Keahlian",
    responses((status = 200, description = "Daftar koneksi dan permintaan koneksi", body = Vec<ConnectionDto>))
)]
pub async fn list_connections(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<ConnectionDto>>> {
    let items: Vec<ConnectionDto> = sqlx::query_as(
        r#"
        SELECT c.id, c.requester_id, c.addressee_id,
               CASE WHEN c.requester_id = ? THEN u_addr.id ELSE u_req.id END AS peer_id,
               CASE WHEN c.requester_id = ? THEN u_addr.full_name ELSE u_req.full_name END AS peer_name,
               CASE WHEN c.requester_id = ? THEN u_addr.headline ELSE u_req.headline END AS peer_headline,
               CASE WHEN c.requester_id = ? THEN u_addr.city ELSE u_req.city END AS peer_city,
               CASE WHEN c.requester_id = ? THEN u_addr.graduation_year ELSE u_req.graduation_year END AS peer_graduation_year,
               c.status, c.message,
               CASE WHEN c.addressee_id = ? THEN 1 ELSE 0 END AS is_incoming,
               c.created_at
        FROM connections c
        JOIN users u_req ON u_req.id = c.requester_id
        JOIN users u_addr ON u_addr.id = c.addressee_id
        WHERE (c.requester_id = ? OR c.addressee_id = ?)
          AND u_req.gender = ? AND u_addr.gender = ?
        ORDER BY c.updated_at DESC
        "#,
    )
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.id)
    .bind(&auth.gender)
    .bind(&auth.gender)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/network/connections",
    tag = "Jejaring Koneksi & Keahlian",
    request_body = CreateConnectionRequest,
    responses((status = 201, description = "Permintaan koneksi terkirim", body = ApiMessage))
)]
pub async fn request_connection(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateConnectionRequest>,
) -> AppResult<(StatusCode, Json<ApiMessage>)> {
    if req.addressee_id == auth.id {
        return Err(AppError::bad_request("Tidak dapat terhubung dengan diri sendiri"));
    }

    let target_gender: Option<String> =
        sqlx::query_scalar("SELECT gender FROM users WHERE id = ? AND is_active = 1")
            .bind(&req.addressee_id)
            .fetch_optional(&state.db)
            .await?;

    let target_gender =
        target_gender.ok_or_else(|| AppError::not_found("Alumni tujuan tidak ditemukan"))?;

    ensure_same_gender_interaction(&auth.gender, &target_gender, "permintaan koneksi")?;

    let existing: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM connections WHERE (requester_id = ? AND addressee_id = ?) OR (requester_id = ? AND addressee_id = ?)",
    )
    .bind(&auth.id)
    .bind(&req.addressee_id)
    .bind(&req.addressee_id)
    .bind(&auth.id)
    .fetch_optional(&state.db)
    .await?;

    if existing.is_some() {
        return Err(AppError::conflict("Permintaan atau koneksi sudah ada"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO connections (id, requester_id, addressee_id, status, message) VALUES (?, ?, ?, 'pending', ?)",
    )
    .bind(id)
    .bind(&auth.id)
    .bind(&req.addressee_id)
    .bind(req.message.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiMessage {
            message: "Permintaan koneksi berhasil dikirim".to_string(),
        }),
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/network/connections/{id}",
    tag = "Jejaring Koneksi & Keahlian",
    params(("id" = String, Path, description = "ID Koneksi")),
    request_body = RespondConnectionRequest,
    responses((status = 200, description = "Status koneksi diperbarui", body = ApiMessage))
)]
pub async fn respond_connection(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<RespondConnectionRequest>,
) -> AppResult<Json<ApiMessage>> {
    if req.status != "accepted" && req.status != "rejected" {
        return Err(AppError::bad_request(
            "Status harus 'accepted' atau 'rejected'",
        ));
    }

    let res = sqlx::query(
        "UPDATE connections SET status = ?, updated_at = datetime('now') WHERE id = ? AND addressee_id = ? AND status = 'pending'",
    )
    .bind(&req.status)
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "Permintaan koneksi tidak ditemukan atau sudah diproses",
        ));
    }

    Ok(Json(ApiMessage {
        message: format!("Permintaan koneksi telah {}", req.status),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/network/skills/{user_skill_id}/endorse",
    tag = "Jejaring Koneksi & Keahlian",
    params(("user_skill_id" = String, Path, description = "ID Keahlian Alumni")),
    request_body = EndorseSkillRequest,
    responses((status = 201, description = "Rekomendasi keahlian diberikan", body = ApiMessage))
)]
pub async fn endorse_skill(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(user_skill_id): Path<String>,
    Json(req): Json<EndorseSkillRequest>,
) -> AppResult<(StatusCode, Json<ApiMessage>)> {
    let owner: Option<(String, String)> = sqlx::query_as(
        "SELECT u.id, u.gender FROM user_skills us JOIN users u ON u.id = us.user_id WHERE us.id = ?",
    )
    .bind(&user_skill_id)
    .fetch_optional(&state.db)
    .await?;

    let (owner_id, owner_gender) =
        owner.ok_or_else(|| AppError::not_found("Keahlian alumni tidak ditemukan"))?;

    if owner_id == auth.id {
        return Err(AppError::bad_request(
            "Tidak dapat merekomendasikan keahlian diri sendiri",
        ));
    }

    ensure_same_gender_interaction(&auth.gender, &owner_gender, "rekomendasi keahlian")?;

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO skill_endorsements (id, user_skill_id, endorser_id, note) VALUES (?, ?, ?, ?)",
    )
    .bind(id)
    .bind(&user_skill_id)
    .bind(&auth.id)
    .bind(req.note.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiMessage {
            message: "Rekomendasi keahlian berhasil ditambahkan".to_string(),
        }),
    ))
}
