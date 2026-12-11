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
        ApiMessage, CreateMentorshipOfferRequest, MentorshipOfferDto, MentorshipRequestDto,
        RequestMentorshipPayload,
    },
    privacy::ensure_same_gender_interaction,
};

#[utoipa::path(
    get,
    path = "/api/v1/mentorships",
    tag = "Program Mentorship",
    responses((status = 200, description = "Daftar sesi mentorship sesama gender", body = Vec<MentorshipOfferDto>))
)]
pub async fn list_mentorship_offers(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<MentorshipOfferDto>>> {
    // Sesuai adab Ma'had, mentorship dipasangkan sesama jenis (ikhwan-ikhwan, akhwat-akhwat)
    let items: Vec<MentorshipOfferDto> = sqlx::query_as(
        r#"
        SELECT m.id, m.mentor_id, u.full_name AS mentor_name, u.headline AS mentor_headline,
               u.graduation_year AS mentor_graduation_year, m.topic_category, m.title,
               m.description, m.max_mentees, m.target_gender, m.is_active, m.created_at
        FROM mentorship_offers m
        JOIN users u ON u.id = m.mentor_id
        WHERE m.is_active = 1 AND m.target_gender = ?
        ORDER BY m.created_at DESC
        "#,
    )
    .bind(&auth.gender)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/mentorships",
    tag = "Program Mentorship",
    request_body = CreateMentorshipOfferRequest,
    responses((status = 201, description = "Penawaran mentorship dibuka", body = MentorshipOfferDto))
)]
pub async fn create_mentorship_offer(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateMentorshipOfferRequest>,
) -> AppResult<(StatusCode, Json<MentorshipOfferDto>)> {
    if req.title.trim().is_empty() || req.description.trim().is_empty() {
        return Err(AppError::bad_request("Judul dan deskripsi bimbingan wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO mentorship_offers (id, mentor_id, topic_category, title, description, max_mentees, target_gender)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.topic_category.trim())
    .bind(req.title.trim())
    .bind(req.description.trim())
    .bind(req.max_mentees.unwrap_or(3).clamp(1, 20))
    .bind(&auth.gender)
    .execute(&state.db)
    .await?;

    let item: MentorshipOfferDto = sqlx::query_as(
        r#"
        SELECT m.id, m.mentor_id, u.full_name AS mentor_name, u.headline AS mentor_headline,
               u.graduation_year AS mentor_graduation_year, m.topic_category, m.title,
               m.description, m.max_mentees, m.target_gender, m.is_active, m.created_at
        FROM mentorship_offers m
        JOIN users u ON u.id = m.mentor_id
        WHERE m.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/mentorships/{id}/request",
    tag = "Program Mentorship",
    params(("id" = String, Path, description = "ID Penawaran Mentorship")),
    request_body = RequestMentorshipPayload,
    responses((status = 201, description = "Permintaan bimbingan dikirim", body = ApiMessage))
)]
pub async fn request_mentorship(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<RequestMentorshipPayload>,
) -> AppResult<(StatusCode, Json<ApiMessage>)> {
    let offer: Option<(String, String)> = sqlx::query_as(
        "SELECT mentor_id, target_gender FROM mentorship_offers WHERE id = ? AND is_active = 1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?;

    let (mentor_id, target_gender) =
        offer.ok_or_else(|| AppError::not_found("Sesi mentorship tidak ditemukan"))?;

    if mentor_id == auth.id {
        return Err(AppError::bad_request(
            "Tidak dapat mendaftar pada sesi mentorship sendiri",
        ));
    }
    ensure_same_gender_interaction(&auth.gender, &target_gender, "pendaftaran mentorship")?;

    let req_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO mentorship_requests (id, offer_id, mentee_id, goal_statement) VALUES (?, ?, ?, ?)",
    )
    .bind(req_id)
    .bind(&id)
    .bind(&auth.id)
    .bind(req.goal_statement.trim())
    .execute(&state.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiMessage {
            message: "Permintaan mentorship berhasil dikirim".to_string(),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/mentorships/my-requests",
    tag = "Program Mentorship",
    responses((status = 200, description = "Daftar permintaan mentorship terkait pengguna", body = Vec<MentorshipRequestDto>))
)]
pub async fn list_my_mentorship_requests(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<MentorshipRequestDto>>> {
    let items: Vec<MentorshipRequestDto> = sqlx::query_as(
        r#"
        SELECT mr.id, mr.offer_id, mo.title AS offer_title, mr.mentee_id,
               u_mentee.full_name AS mentee_name, u_mentor.full_name AS mentor_name,
               mr.goal_statement, mr.status, mr.mentor_notes, mr.created_at
        FROM mentorship_requests mr
        JOIN mentorship_offers mo ON mo.id = mr.offer_id
        JOIN users u_mentee ON u_mentee.id = mr.mentee_id
        JOIN users u_mentor ON u_mentor.id = mo.mentor_id
        WHERE mr.mentee_id = ? OR mo.mentor_id = ?
        ORDER BY mr.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}
