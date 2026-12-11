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
    models::{ApiMessage, ApplyJobRequest, CreateJobRequest, JobPostingDto},
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct JobQuery {
    pub role_type: Option<String>,
    pub city: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/jobs",
    tag = "Papan Lowongan & Pengajar",
    params(JobQuery),
    responses((status = 200, description = "Daftar lowongan pengajar/dai sesuai adab gender", body = Vec<JobPostingDto>))
)]
pub async fn list_jobs(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<JobQuery>,
) -> AppResult<Json<Vec<JobPostingDto>>> {
    let city_like = query
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let items: Vec<JobPostingDto> = sqlx::query_as(
        r#"
        SELECT j.id, j.posted_by, u.full_name AS poster_name, j.institution_id,
               i.name AS institution_name, j.title, j.role_type, j.target_gender,
               j.location_city, j.location_province, j.work_mode, j.qualifications,
               j.description, j.application_instruction, j.deadline, j.is_active, j.created_at
        FROM job_postings j
        JOIN users u ON u.id = j.posted_by
        LEFT JOIN institutions i ON i.id = j.institution_id
        WHERE j.is_active = 1
          AND (j.target_gender = ? OR j.target_gender = 'keduanya' OR ? = 1)
          AND (? IS NULL OR j.role_type = ?)
          AND (? IS NULL OR lower(j.location_city) LIKE ?)
        ORDER BY j.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(&auth.gender)
    .bind(if auth.is_admin() { 1 } else { 0 })
    .bind(query.role_type.as_deref())
    .bind(query.role_type.as_deref())
    .bind(&city_like)
    .bind(&city_like)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/jobs",
    tag = "Papan Lowongan & Pengajar",
    request_body = CreateJobRequest,
    responses((status = 201, description = "Lowongan dipublikasikan", body = JobPostingDto))
)]
pub async fn create_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateJobRequest>,
) -> AppResult<(StatusCode, Json<JobPostingDto>)> {
    if req.title.trim().is_empty() || req.location_city.trim().is_empty() {
        return Err(AppError::bad_request("Judul dan kota lokasi wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO job_postings
            (id, posted_by, institution_id, title, role_type, target_gender, location_city,
             location_province, work_mode, qualifications, description, application_instruction, deadline)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.institution_id.as_deref())
    .bind(req.title.trim())
    .bind(req.role_type.trim())
    .bind(req.target_gender.trim())
    .bind(req.location_city.trim())
    .bind(req.location_province.as_deref().unwrap_or("").trim())
    .bind(req.work_mode.as_deref().unwrap_or("onsite").trim())
    .bind(req.qualifications.trim())
    .bind(req.description.trim())
    .bind(req.application_instruction.as_deref().unwrap_or("").trim())
    .bind(req.deadline.as_deref())
    .execute(&state.db)
    .await?;

    let item: JobPostingDto = sqlx::query_as(
        r#"
        SELECT j.id, j.posted_by, u.full_name AS poster_name, j.institution_id,
               i.name AS institution_name, j.title, j.role_type, j.target_gender,
               j.location_city, j.location_province, j.work_mode, j.qualifications,
               j.description, j.application_instruction, j.deadline, j.is_active, j.created_at
        FROM job_postings j
        JOIN users u ON u.id = j.posted_by
        LEFT JOIN institutions i ON i.id = j.institution_id
        WHERE j.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/jobs/{id}/apply",
    tag = "Papan Lowongan & Pengajar",
    params(("id" = String, Path, description = "ID Lowongan")),
    request_body = ApplyJobRequest,
    responses((status = 201, description = "Lamaran pengajar terkirim", body = ApiMessage))
)]
pub async fn apply_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<ApplyJobRequest>,
) -> AppResult<(StatusCode, Json<ApiMessage>)> {
    let target_gender: Option<String> =
        sqlx::query_scalar("SELECT target_gender FROM job_postings WHERE id = ? AND is_active = 1")
            .bind(&id)
            .fetch_optional(&state.db)
            .await?;

    let target_gender =
        target_gender.ok_or_else(|| AppError::not_found("Lowongan tidak ditemukan atau tutup"))?;

    if target_gender != "keduanya" && target_gender != auth.gender {
        return Err(AppError::forbidden(format!(
            "Lowongan ini dikhususkan untuk {target_gender}"
        )));
    }

    let app_id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO job_applications (id, job_id, applicant_id, cover_note) VALUES (?, ?, ?, ?)")
        .bind(app_id)
        .bind(&id)
        .bind(&auth.id)
        .bind(req.cover_note.trim())
        .execute(&state.db)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiMessage {
            message: "Pengajuan diri untuk lowongan berhasil dikirim".to_string(),
        }),
    ))
}
