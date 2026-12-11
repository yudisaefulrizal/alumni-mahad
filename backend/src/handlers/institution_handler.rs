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
    models::{ApiMessage, CreateInstitutionRequest, InstitutionDto},
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct InstitutionQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub city: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/institutions",
    tag = "Direktori Lembaga Alumni",
    params(InstitutionQuery),
    responses((status = 200, description = "Daftar lembaga pendidikan/dakwah alumni", body = Vec<InstitutionDto>))
)]
pub async fn list_institutions(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<InstitutionQuery>,
) -> AppResult<Json<Vec<InstitutionDto>>> {
    let q_like = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let city_like = query
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let items: Vec<InstitutionDto> = sqlx::query_as(
        r#"
        SELECT i.id, i.name, i.category, i.city, i.province, i.country,
               i.address, i.website, i.official_contact, i.description,
               i.established_year, i.created_by,
               COUNT(ia.id) AS alumni_count
        FROM institutions i
        LEFT JOIN institution_alumni ia ON ia.institution_id = i.id AND ia.is_active = 1
        WHERE (? IS NULL OR lower(i.name) LIKE ? OR lower(i.description) LIKE ?)
          AND (? IS NULL OR i.category = ?)
          AND (? IS NULL OR lower(i.city) LIKE ?)
        GROUP BY i.id
        ORDER BY alumni_count DESC, i.name ASC
        LIMIT 100
        "#,
    )
    .bind(&q_like)
    .bind(&q_like)
    .bind(&q_like)
    .bind(query.category.as_deref())
    .bind(query.category.as_deref())
    .bind(&city_like)
    .bind(&city_like)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/institutions",
    tag = "Direktori Lembaga Alumni",
    request_body = CreateInstitutionRequest,
    responses((status = 201, description = "Lembaga ditambahkan", body = InstitutionDto))
)]
pub async fn create_institution(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateInstitutionRequest>,
) -> AppResult<(StatusCode, Json<InstitutionDto>)> {
    if req.name.trim().is_empty() || req.city.trim().is_empty() {
        return Err(AppError::bad_request("Nama lembaga dan kota wajib diisi"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO institutions
            (id, name, category, city, province, country, address, website, official_contact, description, established_year, created_by)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(req.name.trim())
    .bind(req.category.trim())
    .bind(req.city.trim())
    .bind(req.province.as_deref().unwrap_or("").trim())
    .bind(req.country.as_deref().unwrap_or("Indonesia").trim())
    .bind(req.address.as_deref().unwrap_or("").trim())
    .bind(req.website.as_deref().unwrap_or("").trim())
    .bind(req.official_contact.as_deref().unwrap_or("").trim())
    .bind(req.description.as_deref().unwrap_or("").trim())
    .bind(req.established_year)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    if let Some(role) = req.my_role.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let link_id = Uuid::new_v4().to_string();
        let _ = sqlx::query(
            "INSERT INTO institution_alumni (id, institution_id, user_id, role_in_institution) VALUES (?, ?, ?, ?)",
        )
        .bind(link_id)
        .bind(&id)
        .bind(&auth.id)
        .bind(role)
        .execute(&state.db)
        .await;
    }

    let item: InstitutionDto = sqlx::query_as(
        r#"
        SELECT i.id, i.name, i.category, i.city, i.province, i.country,
               i.address, i.website, i.official_contact, i.description,
               i.established_year, i.created_by,
               COUNT(ia.id) AS alumni_count
        FROM institutions i
        LEFT JOIN institution_alumni ia ON ia.institution_id = i.id AND ia.is_active = 1
        WHERE i.id = ?
        GROUP BY i.id
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/institutions/{id}/join",
    tag = "Direktori Lembaga Alumni",
    params(("id" = String, Path, description = "ID Lembaga")),
    responses((status = 200, description = "Tautan pengabdian alumni tercatat", body = ApiMessage))
)]
pub async fn join_institution(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<ApiMessage>> {
    let link_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT OR IGNORE INTO institution_alumni (id, institution_id, user_id, role_in_institution) VALUES (?, ?, ?, 'pengajar')",
    )
    .bind(link_id)
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiMessage {
        message: "Pengabdian Anda di lembaga ini berhasil ditautkan".to_string(),
    }))
}
