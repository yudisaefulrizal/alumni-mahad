use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    models::{ApiMessage, CreateEventRequest, EventDto, RsvpEventRequest},
};

#[utoipa::path(
    get,
    path = "/api/v1/events",
    tag = "Agenda Kajian, Dauroh & Reuni",
    responses((status = 200, description = "Daftar agenda kegiatan", body = Vec<EventDto>))
)]
pub async fn list_events(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<EventDto>>> {
    let items: Vec<EventDto> = sqlx::query_as(
        r#"
        SELECT e.id, e.organizer_id, u.full_name AS organizer_name, e.title, e.event_type,
               e.speaker, e.description, e.location_name, e.city, e.is_online, e.online_link,
               e.target_gender, e.start_time, e.end_time, e.capacity, e.rsvp_count,
               (SELECT r.attendance_status FROM event_rsvps r WHERE r.event_id = e.id AND r.user_id = ?) AS my_rsvp_status
        FROM events e
        JOIN users u ON u.id = e.organizer_id
        WHERE e.target_gender = ? OR e.target_gender = 'terpisah_sesuai_adab' OR ? = 1
        ORDER BY e.start_time ASC
        LIMIT 100
        "#,
    )
    .bind(&auth.id)
    .bind(&auth.gender)
    .bind(if auth.is_admin() { 1 } else { 0 })
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/events",
    tag = "Agenda Kajian, Dauroh & Reuni",
    request_body = CreateEventRequest,
    responses((status = 201, description = "Agenda dibuat", body = EventDto))
)]
pub async fn create_event(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateEventRequest>,
) -> AppResult<(StatusCode, Json<EventDto>)> {
    if req.title.trim().is_empty() || req.start_time.trim().is_empty() {
        return Err(AppError::bad_request("Judul dan waktu mulai agenda wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    let target_gender = req
        .target_gender
        .as_deref()
        .unwrap_or("terpisah_sesuai_adab")
        .trim();

    sqlx::query(
        r#"
        INSERT INTO events
            (id, organizer_id, title, event_type, speaker, description, location_name, city,
             is_online, online_link, target_gender, start_time, end_time, capacity)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.title.trim())
    .bind(req.event_type.trim())
    .bind(req.speaker.as_deref().unwrap_or("").trim())
    .bind(req.description.trim())
    .bind(req.location_name.trim())
    .bind(req.city.trim())
    .bind(if req.is_online.unwrap_or(false) { 1 } else { 0 })
    .bind(req.online_link.as_deref().unwrap_or("").trim())
    .bind(target_gender)
    .bind(req.start_time.trim())
    .bind(req.end_time.as_deref())
    .bind(req.capacity)
    .execute(&state.db)
    .await?;

    let item: EventDto = sqlx::query_as(
        r#"
        SELECT e.id, e.organizer_id, u.full_name AS organizer_name, e.title, e.event_type,
               e.speaker, e.description, e.location_name, e.city, e.is_online, e.online_link,
               e.target_gender, e.start_time, e.end_time, e.capacity, e.rsvp_count,
               NULL AS my_rsvp_status
        FROM events e
        JOIN users u ON u.id = e.organizer_id
        WHERE e.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/events/{id}/rsvp",
    tag = "Agenda Kajian, Dauroh & Reuni",
    params(("id" = String, Path, description = "ID Agenda")),
    request_body = RsvpEventRequest,
    responses((status = 200, description = "Konfirmasi kehadiran tersimpan", body = ApiMessage))
)]
pub async fn rsvp_event(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<RsvpEventRequest>,
) -> AppResult<Json<ApiMessage>> {
    let target_gender: Option<String> =
        sqlx::query_scalar("SELECT target_gender FROM events WHERE id = ?")
            .bind(&id)
            .fetch_optional(&state.db)
            .await?;

    let target_gender =
        target_gender.ok_or_else(|| AppError::not_found("Agenda tidak ditemukan"))?;

    if target_gender != "terpisah_sesuai_adab" && target_gender != auth.gender {
        return Err(AppError::forbidden(format!(
            "Agenda ini khusus untuk {target_gender}"
        )));
    }

    let rsvp_id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO event_rsvps (id, event_id, user_id, attendance_status)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(event_id, user_id) DO UPDATE SET attendance_status = excluded.attendance_status
        "#,
    )
    .bind(rsvp_id)
    .bind(&id)
    .bind(&auth.id)
    .bind(req.attendance_status.trim())
    .execute(&state.db)
    .await?;

    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM event_rsvps WHERE event_id = ? AND attendance_status IN ('hadir', 'insyaallah')",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    sqlx::query("UPDATE events SET rsvp_count = ? WHERE id = ?")
        .bind(count.0)
        .bind(&id)
        .execute(&state.db)
        .await?;

    Ok(Json(ApiMessage {
        message: "Konfirmasi kehadiran berhasil disimpan".to_string(),
    }))
}
