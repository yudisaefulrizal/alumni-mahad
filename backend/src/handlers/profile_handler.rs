use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    handlers::auth_handler::user_row_to_profile_dto,
    models::{
        AddSkillRequest, AlumniDetailDto, AlumniProfileDto, ApiMessage, CreateEducationRequest,
        CreateExperienceRequest, CreateTahfizhSanadRequest, EducationDto, ExperienceDto,
        TahfizhSanadDto, UpdateProfileRequest, UserRow, UserSkillDto,
    },
    privacy::can_view_private_contact,
};

#[utoipa::path(
    get,
    path = "/api/v1/alumni/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Alumni")),
    responses((status = 200, description = "Detail profil alumni", body = AlumniDetailDto))
)]
pub async fn get_alumni_detail(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<AlumniDetailDto>> {
    let row: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = ? AND is_active = 1")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::not_found("Profil alumni tidak ditemukan"))?;

    let can_view = can_view_private_contact(
        &state.db,
        &auth,
        &row.id,
        &row.gender,
        &row.contact_visibility,
    )
    .await?;

    let profile = user_row_to_profile_dto(&row, can_view, &auth.gender, &auth.id);

    let tahfizh_sanad: Vec<TahfizhSanadDto> = sqlx::query_as(
        "SELECT id, user_id, category, title, juz_count, teacher_name, institution, year_obtained, notes FROM alumni_tahfizh_sanad WHERE user_id = ? ORDER BY year_obtained DESC",
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await?;

    let educations: Vec<EducationDto> = sqlx::query_as(
        "SELECT id, user_id, institution_name, degree, field_of_study, country, start_year, end_year, is_current, description FROM alumni_educations WHERE user_id = ? ORDER BY start_year DESC",
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await?;

    let experiences: Vec<ExperienceDto> = sqlx::query_as(
        "SELECT id, user_id, role_title, organization_name, category, city, start_year, end_year, is_current, description FROM alumni_experiences WHERE user_id = ? ORDER BY start_year DESC",
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await?;

    let skills: Vec<UserSkillDto> = sqlx::query_as(
        r#"
        SELECT us.id AS user_skill_id, s.id AS skill_id, s.name AS skill_name, us.proficiency,
               COUNT(se.id) AS endorsements_count
        FROM user_skills us
        JOIN skills s ON s.id = us.skill_id
        LEFT JOIN skill_endorsements se ON se.user_skill_id = us.id
        WHERE us.user_id = ?
        GROUP BY us.id, s.id, s.name, us.proficiency
        ORDER BY endorsements_count DESC, s.name ASC
        "#,
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await?;

    let connection_status: Option<String> = if auth.id == id || auth.gender != row.gender {
        None
    } else {
        sqlx::query_scalar(
            r#"
            SELECT status FROM connections
            WHERE (requester_id = ? AND addressee_id = ?) OR (requester_id = ? AND addressee_id = ?)
            LIMIT 1
            "#,
        )
        .bind(&auth.id)
        .bind(&id)
        .bind(&id)
        .bind(&auth.id)
        .fetch_optional(&state.db)
        .await?
    };

    Ok(Json(AlumniDetailDto {
        profile,
        tahfizh_sanad,
        educations,
        experiences,
        skills,
        connection_status,
    }))
}

#[utoipa::path(
    put,
    path = "/api/v1/profile",
    tag = "Profil Alumni",
    request_body = UpdateProfileRequest,
    responses((status = 200, description = "Profil diperbarui", body = AlumniProfileDto))
)]
pub async fn update_my_profile(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<Json<AlumniProfileDto>> {
    if let Some(ref vis) = req.contact_visibility {
        if !matches!(
            vis.as_str(),
            "same_gender_alumni" | "connections_same_gender" | "admin_only"
        ) {
            return Err(AppError::bad_request("Nilai contact_visibility tidak valid"));
        }
    }

    sqlx::query(
        r#"
        UPDATE users SET
            full_name = COALESCE(?, full_name),
            kunyah_or_nickname = COALESCE(?, kunyah_or_nickname),
            headline = COALESCE(?, headline),
            bio = COALESCE(?, bio),
            current_role = COALESCE(?, current_role),
            current_institution = COALESCE(?, current_institution),
            city = COALESCE(?, city),
            province = COALESCE(?, province),
            country = COALESCE(?, country),
            phone = COALESCE(?, phone),
            whatsapp = COALESCE(?, whatsapp),
            telegram = COALESCE(?, telegram),
            contact_visibility = COALESCE(?, contact_visibility),
            avatar_url = COALESCE(?, avatar_url),
            updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(req.full_name.as_deref().map(str::trim))
    .bind(req.kunyah_or_nickname.as_deref().map(str::trim))
    .bind(req.headline.as_deref().map(str::trim))
    .bind(req.bio.as_deref().map(str::trim))
    .bind(req.current_role.as_deref().map(str::trim))
    .bind(req.current_institution.as_deref().map(str::trim))
    .bind(req.city.as_deref().map(str::trim))
    .bind(req.province.as_deref().map(str::trim))
    .bind(req.country.as_deref().map(str::trim))
    .bind(req.phone.as_deref().map(str::trim))
    .bind(req.whatsapp.as_deref().map(str::trim))
    .bind(req.telegram.as_deref().map(str::trim))
    .bind(req.contact_visibility.as_deref())
    .bind(req.avatar_url.as_deref().map(str::trim))
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    let row: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(&auth.id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(user_row_to_profile_dto(
        &row,
        true,
        &auth.gender,
        &auth.id,
    )))
}

#[utoipa::path(
    post,
    path = "/api/v1/profile/tahfizh-sanad",
    tag = "Profil Alumni",
    request_body = CreateTahfizhSanadRequest,
    responses((status = 201, description = "Riwayat tahfizh/sanad ditambahkan", body = TahfizhSanadDto))
)]
pub async fn add_tahfizh_sanad(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateTahfizhSanadRequest>,
) -> AppResult<(StatusCode, Json<TahfizhSanadDto>)> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO alumni_tahfizh_sanad
            (id, user_id, category, title, juz_count, teacher_name, institution, year_obtained, notes)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.category.trim())
    .bind(req.title.trim())
    .bind(req.juz_count)
    .bind(req.teacher_name.as_deref().unwrap_or("").trim())
    .bind(req.institution.as_deref().unwrap_or("").trim())
    .bind(req.year_obtained)
    .bind(req.notes.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    let item: TahfizhSanadDto = sqlx::query_as(
        "SELECT id, user_id, category, title, juz_count, teacher_name, institution, year_obtained, notes FROM alumni_tahfizh_sanad WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/profile/tahfizh-sanad/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Tahfizh/Sanad")),
    responses((status = 200, description = "Berhasil dihapus", body = ApiMessage))
)]
pub async fn delete_tahfizh_sanad(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<ApiMessage>> {
    let res = sqlx::query("DELETE FROM alumni_tahfizh_sanad WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Data tidak ditemukan"));
    }
    Ok(Json(ApiMessage {
        message: "Riwayat tahfizh/sanad dihapus".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/profile/educations",
    tag = "Profil Alumni",
    request_body = CreateEducationRequest,
    responses((status = 201, description = "Pendidikan lanjut ditambahkan", body = EducationDto))
)]
pub async fn add_education(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateEducationRequest>,
) -> AppResult<(StatusCode, Json<EducationDto>)> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO alumni_educations
            (id, user_id, institution_name, degree, field_of_study, country, start_year, end_year, is_current, description)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.institution_name.trim())
    .bind(req.degree.trim())
    .bind(req.field_of_study.trim())
    .bind(req.country.as_deref().unwrap_or("Indonesia").trim())
    .bind(req.start_year)
    .bind(req.end_year)
    .bind(if req.is_current.unwrap_or(false) { 1 } else { 0 })
    .bind(req.description.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    let item: EducationDto = sqlx::query_as(
        "SELECT id, user_id, institution_name, degree, field_of_study, country, start_year, end_year, is_current, description FROM alumni_educations WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/profile/experiences",
    tag = "Profil Alumni",
    request_body = CreateExperienceRequest,
    responses((status = 201, description = "Pengalaman pengabdian/profesi ditambahkan", body = ExperienceDto))
)]
pub async fn add_experience(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateExperienceRequest>,
) -> AppResult<(StatusCode, Json<ExperienceDto>)> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO alumni_experiences
            (id, user_id, role_title, organization_name, category, city, start_year, end_year, is_current, description)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(req.role_title.trim())
    .bind(req.organization_name.trim())
    .bind(req.category.trim())
    .bind(req.city.as_deref().unwrap_or("").trim())
    .bind(req.start_year)
    .bind(req.end_year)
    .bind(if req.is_current.unwrap_or(false) { 1 } else { 0 })
    .bind(req.description.as_deref().unwrap_or("").trim())
    .execute(&state.db)
    .await?;

    let item: ExperienceDto = sqlx::query_as(
        "SELECT id, user_id, role_title, organization_name, category, city, start_year, end_year, is_current, description FROM alumni_experiences WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/profile/skills",
    tag = "Profil Alumni",
    request_body = AddSkillRequest,
    responses((status = 201, description = "Keahlian ditambahkan", body = UserSkillDto))
)]
pub async fn add_skill(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<AddSkillRequest>,
) -> AppResult<(StatusCode, Json<UserSkillDto>)> {
    let name = req.skill_name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Nama keahlian wajib diisi"));
    }
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();

    let existing_skill_id: Option<String> =
        sqlx::query_scalar("SELECT id FROM skills WHERE slug = ? OR lower(name) = lower(?)")
            .bind(&slug)
            .bind(name)
            .fetch_optional(&state.db)
            .await?;

    let skill_id = match existing_skill_id {
        Some(sid) => sid,
        None => {
            let sid = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO skills (id, name, slug) VALUES (?, ?, ?)")
                .bind(&sid)
                .bind(name)
                .bind(&slug)
                .execute(&state.db)
                .await?;
            sid
        }
    };

    let user_skill_id = Uuid::new_v4().to_string();
    let proficiency = req.proficiency.as_deref().unwrap_or("menengah").trim();
    sqlx::query(
        "INSERT INTO user_skills (id, user_id, skill_id, proficiency) VALUES (?, ?, ?, ?)",
    )
    .bind(&user_skill_id)
    .bind(&auth.id)
    .bind(&skill_id)
    .bind(proficiency)
    .execute(&state.db)
    .await?;

    let dto = UserSkillDto {
        user_skill_id,
        skill_id,
        skill_name: name.to_string(),
        proficiency: proficiency.to_string(),
        endorsements_count: 0,
    };

    Ok((StatusCode::CREATED, Json(dto)))
}

#[utoipa::path(
    put,
    path = "/api/v1/profile/tahfizh-sanad/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Tahfizh/Sanad")),
    request_body = CreateTahfizhSanadRequest,
    responses((status = 200, description = "Riwayat tahfizh/sanad diperbarui", body = TahfizhSanadDto))
)]
pub async fn update_tahfizh_sanad(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<CreateTahfizhSanadRequest>,
) -> AppResult<Json<TahfizhSanadDto>> {
    let res = sqlx::query(
        r#"
        UPDATE alumni_tahfizh_sanad SET
            category = ?, title = ?, juz_count = ?, teacher_name = ?,
            institution = ?, year_obtained = ?, notes = ?
        WHERE id = ? AND user_id = ?
        "#,
    )
    .bind(req.category.trim())
    .bind(req.title.trim())
    .bind(req.juz_count)
    .bind(req.teacher_name.as_deref().unwrap_or("").trim())
    .bind(req.institution.as_deref().unwrap_or("").trim())
    .bind(req.year_obtained)
    .bind(req.notes.as_deref().unwrap_or("").trim())
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Data tidak ditemukan"));
    }

    let item: TahfizhSanadDto = sqlx::query_as(
        "SELECT id, user_id, category, title, juz_count, teacher_name, institution, year_obtained, notes FROM alumni_tahfizh_sanad WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(item))
}

#[utoipa::path(
    put,
    path = "/api/v1/profile/educations/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Pendidikan")),
    request_body = CreateEducationRequest,
    responses((status = 200, description = "Pendidikan diperbarui", body = EducationDto))
)]
pub async fn update_education(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<CreateEducationRequest>,
) -> AppResult<Json<EducationDto>> {
    let res = sqlx::query(
        r#"
        UPDATE alumni_educations SET
            institution_name = ?, degree = ?, field_of_study = ?, country = ?,
            start_year = ?, end_year = ?, is_current = ?, description = ?
        WHERE id = ? AND user_id = ?
        "#,
    )
    .bind(req.institution_name.trim())
    .bind(req.degree.trim())
    .bind(req.field_of_study.trim())
    .bind(req.country.as_deref().unwrap_or("Indonesia").trim())
    .bind(req.start_year)
    .bind(req.end_year)
    .bind(if req.is_current.unwrap_or(false) { 1 } else { 0 })
    .bind(req.description.as_deref().unwrap_or("").trim())
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Data tidak ditemukan"));
    }

    let item: EducationDto = sqlx::query_as(
        "SELECT id, user_id, institution_name, degree, field_of_study, country, start_year, end_year, is_current, description FROM alumni_educations WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(item))
}

#[utoipa::path(
    delete,
    path = "/api/v1/profile/educations/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Pendidikan")),
    responses((status = 200, description = "Pendidikan dihapus", body = ApiMessage))
)]
pub async fn delete_education(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<ApiMessage>> {
    let res = sqlx::query("DELETE FROM alumni_educations WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Data tidak ditemukan"));
    }
    Ok(Json(ApiMessage {
        message: "Riwayat pendidikan dihapus".to_string(),
    }))
}

#[utoipa::path(
    put,
    path = "/api/v1/profile/experiences/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Pengalaman")),
    request_body = CreateExperienceRequest,
    responses((status = 200, description = "Pengalaman diperbarui", body = ExperienceDto))
)]
pub async fn update_experience(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<CreateExperienceRequest>,
) -> AppResult<Json<ExperienceDto>> {
    let res = sqlx::query(
        r#"
        UPDATE alumni_experiences SET
            role_title = ?, organization_name = ?, category = ?, city = ?,
            start_year = ?, end_year = ?, is_current = ?, description = ?
        WHERE id = ? AND user_id = ?
        "#,
    )
    .bind(req.role_title.trim())
    .bind(req.organization_name.trim())
    .bind(req.category.trim())
    .bind(req.city.as_deref().unwrap_or("").trim())
    .bind(req.start_year)
    .bind(req.end_year)
    .bind(if req.is_current.unwrap_or(false) { 1 } else { 0 })
    .bind(req.description.as_deref().unwrap_or("").trim())
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Data tidak ditemukan"));
    }

    let item: ExperienceDto = sqlx::query_as(
        "SELECT id, user_id, role_title, organization_name, category, city, start_year, end_year, is_current, description FROM alumni_experiences WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(item))
}

#[utoipa::path(
    delete,
    path = "/api/v1/profile/experiences/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Pengalaman")),
    responses((status = 200, description = "Pengalaman dihapus", body = ApiMessage))
)]
pub async fn delete_experience(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<ApiMessage>> {
    let res = sqlx::query("DELETE FROM alumni_experiences WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Data tidak ditemukan"));
    }
    Ok(Json(ApiMessage {
        message: "Riwayat pengabdian dihapus".to_string(),
    }))
}

#[utoipa::path(
    delete,
    path = "/api/v1/profile/skills/{id}",
    tag = "Profil Alumni",
    params(("id" = String, Path, description = "ID Keahlian Alumni")),
    responses((status = 200, description = "Keahlian dihapus", body = ApiMessage))
)]
pub async fn delete_skill(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<ApiMessage>> {
    let res = sqlx::query("DELETE FROM user_skills WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Keahlian tidak ditemukan"));
    }
    Ok(Json(ApiMessage {
        message: "Keahlian dihapus".to_string(),
    }))
}
