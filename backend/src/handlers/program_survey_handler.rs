use axum::{extract::State, http::StatusCode, Json};
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    models::{
        CreateMahadProgramRequest, MahadProgramDto, SubmitTracerSurveyRequest, TracerSurveyDto,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/mahad-programs",
    tag = "Program Resmi Ma'had & Survei Kiprah",
    responses((status = 200, description = "Info program resmi Ma'had (read-only bagi alumni)", body = Vec<MahadProgramDto>))
)]
pub async fn list_mahad_programs(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<MahadProgramDto>>> {
    let items: Vec<MahadProgramDto> = sqlx::query_as(
        r#"
        SELECT id, title, program_type, description, schedule_info, contact_official,
               external_info_url, is_active, updated_at
        FROM mahad_programs
        WHERE is_active = 1
        ORDER BY updated_at DESC
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/mahad-programs",
    tag = "Program Resmi Ma'had & Survei Kiprah",
    request_body = CreateMahadProgramRequest,
    responses((status = 201, description = "Program resmi Ma'had ditambahkan (khusus admin)", body = MahadProgramDto))
)]
pub async fn create_mahad_program(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateMahadProgramRequest>,
) -> AppResult<(StatusCode, Json<MahadProgramDto>)> {
    if !auth.is_admin() {
        return Err(AppError::forbidden(
            "Papan program resmi Ma'had hanya dapat dikelola oleh Admin Ma'had",
        ));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO mahad_programs
            (id, title, program_type, description, schedule_info, contact_official, external_info_url)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(req.title.trim())
    .bind(req.program_type.trim())
    .bind(req.description.trim())
    .bind(req.schedule_info.as_deref().unwrap_or("").trim())
    .bind(req.contact_official.as_deref().unwrap_or("").trim())
    .bind(req.external_info_url.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    let item: MahadProgramDto = sqlx::query_as(
        "SELECT id, title, program_type, description, schedule_info, contact_official, external_info_url, is_active, updated_at FROM mahad_programs WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    get,
    path = "/api/v1/surveys/my",
    tag = "Program Resmi Ma'had & Survei Kiprah",
    responses((status = 200, description = "Riwayat survei kiprah alumni milik pengguna", body = Vec<TracerSurveyDto>))
)]
pub async fn list_my_surveys(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<TracerSurveyDto>>> {
    let items: Vec<TracerSurveyDto> = sqlx::query_as(
        r#"
        SELECT id, user_id, current_activity, institution_name, city, country,
               is_teaching_quran, monthly_teaching_hours, mahad_feedback, suggestions, submitted_at
        FROM tracer_surveys
        WHERE user_id = ?
        ORDER BY submitted_at DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/surveys",
    tag = "Program Resmi Ma'had & Survei Kiprah",
    request_body = SubmitTracerSurveyRequest,
    responses((status = 201, description = "Survei kiprah alumni tersimpan", body = TracerSurveyDto))
)]
pub async fn submit_survey(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<SubmitTracerSurveyRequest>,
) -> AppResult<(StatusCode, Json<TracerSurveyDto>)> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO tracer_surveys
            (id, user_id, current_activity, institution_name, city, country,
             is_teaching_quran, monthly_teaching_hours, mahad_feedback, suggestions)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.current_activity.trim())
    .bind(req.institution_name.as_deref().unwrap_or("").trim())
    .bind(req.city.as_deref().unwrap_or("").trim())
    .bind(req.country.as_deref().unwrap_or("Indonesia").trim())
    .bind(if req.is_teaching_quran.unwrap_or(false) { 1 } else { 0 })
    .bind(req.monthly_teaching_hours.unwrap_or(0).max(0))
    .bind(req.mahad_feedback.as_deref().unwrap_or("").trim())
    .bind(req.suggestions.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    let item: TracerSurveyDto = sqlx::query_as(
        "SELECT id, user_id, current_activity, institution_name, city, country, is_teaching_quran, monthly_teaching_hours, mahad_feedback, suggestions, submitted_at FROM tracer_surveys WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}
