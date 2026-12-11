use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{
    auth::{AppState, AuthUser},
    error::AppResult,
    handlers::auth_handler::user_row_to_profile_dto,
    models::{
        AlumniProfileDto, DirectoryResponse, EntityDistributionDto, RegionDistributionDto, UserRow,
    },
    privacy::can_view_private_contact,
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct DirectoryQuery {
    pub q: Option<String>,
    pub graduation_year: Option<i64>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub institution: Option<String>,
    pub education: Option<String>,
    pub skill: Option<String>,
    /// Filter gender opsional; default sistem memprioritaskan adab komunitas
    pub gender: Option<String>,
    pub limit: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/api/v1/directory/alumni",
    tag = "Direktori & Sebaran Alumni",
    params(DirectoryQuery),
    responses((status = 200, description = "Daftar alumni dan ringkasan sebaran wilayah", body = DirectoryResponse))
)]
pub async fn search_alumni(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<DirectoryQuery>,
) -> AppResult<Json<DirectoryResponse>> {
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
    let country_like = query
        .country
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let inst_like = query
        .institution
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let edu_like = query
        .education
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let skill_like = query
        .skill
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let limit = query.limit.unwrap_or(50).clamp(1, 100);

    let rows: Vec<UserRow> = sqlx::query_as(
        r#"
        SELECT DISTINCT u.*
        FROM users u
        LEFT JOIN user_skills us ON us.user_id = u.id
        LEFT JOIN skills s ON s.id = us.skill_id
        LEFT JOIN alumni_educations ae ON ae.user_id = u.id
        WHERE u.is_active = 1
          AND (? IS NULL OR lower(u.full_name) LIKE ? OR lower(u.headline) LIKE ? OR lower(u.current_role) LIKE ?)
          AND (? IS NULL OR u.graduation_year = ?)
          AND (? IS NULL OR lower(u.city) LIKE ?)
          AND (? IS NULL OR lower(u.country) LIKE ?)
          AND (? IS NULL OR lower(u.current_institution) LIKE ?)
          AND (? IS NULL OR lower(ae.institution_name) LIKE ?)
          AND (? IS NULL OR lower(s.name) LIKE ?)
          AND (? IS NULL OR u.gender = ?)
        ORDER BY u.graduation_year DESC, u.full_name ASC
        LIMIT ?
        "#,
    )
    .bind(&q_like)
    .bind(&q_like)
    .bind(&q_like)
    .bind(&q_like)
    .bind(query.graduation_year)
    .bind(query.graduation_year)
    .bind(&city_like)
    .bind(&city_like)
    .bind(&country_like)
    .bind(&country_like)
    .bind(&inst_like)
    .bind(&inst_like)
    .bind(&edu_like)
    .bind(&edu_like)
    .bind(&skill_like)
    .bind(&skill_like)
    .bind(query.gender.as_deref())
    .bind(query.gender.as_deref())
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    let mut items: Vec<AlumniProfileDto> = Vec::with_capacity(rows.len());
    for row in &rows {
        let can_view = can_view_private_contact(
            &state.db,
            &auth,
            &row.id,
            &row.gender,
            &row.contact_visibility,
        )
        .await?;
        items.push(user_row_to_profile_dto(
            row,
            can_view,
            &auth.gender,
            &auth.id,
        ));
    }

    let distribution: Vec<RegionDistributionDto> = sqlx::query_as(
        r#"
        SELECT country, province, city, COUNT(*) AS alumni_count
        FROM users
        WHERE is_active = 1 AND trim(city) <> ''
        GROUP BY country, province, city
        ORDER BY alumni_count DESC, city ASC
        LIMIT 30
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let workplace_distribution: Vec<EntityDistributionDto> = sqlx::query_as(
        r#"
        SELECT trim(current_institution) AS name, COUNT(*) AS alumni_count
        FROM users
        WHERE is_active = 1 AND trim(current_institution) <> ''
        GROUP BY lower(trim(current_institution))
        ORDER BY alumni_count DESC, name ASC
        LIMIT 30
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let education_distribution: Vec<EntityDistributionDto> = sqlx::query_as(
        r#"
        SELECT trim(ae.institution_name) AS name, COUNT(DISTINCT ae.user_id) AS alumni_count
        FROM alumni_educations ae
        JOIN users u ON u.id = ae.user_id AND u.is_active = 1
        WHERE trim(ae.institution_name) <> ''
        GROUP BY lower(trim(ae.institution_name))
        ORDER BY alumni_count DESC, name ASC
        LIMIT 30
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let total = items.len() as i64;
    Ok(Json(DirectoryResponse {
        items,
        distribution,
        workplace_distribution,
        education_distribution,
        total,
    }))
}
