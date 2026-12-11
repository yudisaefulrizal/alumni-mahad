use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    models::{ApiMessage, EndorseSkillRequest},
    privacy::ensure_same_gender_interaction,
};

#[utoipa::path(
    post,
    path = "/api/v1/network/skills/{user_skill_id}/endorse",
    tag = "Rekomendasi Keahlian",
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
