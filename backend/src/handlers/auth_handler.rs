use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use crate::{
    auth::{
        build_auth_cookie, build_logout_cookie, hash_password, issue_jwt, verify_password,
        AppState, AuthUser,
    },
    error::{AppError, AppResult},
    models::{AlumniProfileDto, ApiMessage, AuthResponse, LoginRequest, RegisterRequest, UserRow},
};

pub fn user_row_to_profile_dto(
    row: &UserRow,
    can_view_contact: bool,
    viewer_gender: &str,
    viewer_id: &str,
) -> AlumniProfileDto {
    let can_connect = viewer_id != row.id && viewer_gender == row.gender;
    AlumniProfileDto {
        id: row.id.clone(),
        full_name: row.full_name.clone(),
        kunyah_or_nickname: row.kunyah_or_nickname.clone(),
        gender: row.gender.clone(),
        role: row.role.clone(),
        graduation_year: row.graduation_year,
        alumni_code: row.alumni_code.clone(),
        headline: row.headline.clone(),
        bio: row.bio.clone(),
        current_role: row.current_role.clone(),
        current_institution: row.current_institution.clone(),
        city: row.city.clone(),
        province: row.province.clone(),
        country: row.country.clone(),
        contact_visibility: row.contact_visibility.clone(),
        is_verified: row.is_verified != 0,
        can_view_contact,
        can_connect,
        avatar_url: row.avatar_url.clone(),
        email: if can_view_contact {
            Some(row.email.clone())
        } else {
            None
        },
        phone: if can_view_contact && !row.phone.is_empty() {
            Some(row.phone.clone())
        } else {
            None
        },
        whatsapp: if can_view_contact && !row.whatsapp.is_empty() {
            Some(row.whatsapp.clone())
        } else {
            None
        },
        telegram: if can_view_contact && !row.telegram.is_empty() {
            Some(row.telegram.clone())
        } else {
            None
        },
        created_at: row.created_at.clone(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses((status = 201, description = "Registrasi alumni berhasil", body = AuthResponse))
)]
pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(StatusCode, CookieJar, Json<AuthResponse>)> {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(AppError::bad_request("Format email tidak valid"));
    }
    if req.password.len() < 8 {
        return Err(AppError::bad_request("Kata sandi minimal 8 karakter"));
    }
    let gender = req.gender.trim().to_lowercase();
    if gender != "ikhwan" && gender != "akhwat" {
        return Err(AppError::bad_request(
            "Gender wajib bernilai 'ikhwan' atau 'akhwat'",
        ));
    }
    if req.full_name.trim().is_empty() {
        return Err(AppError::bad_request("Nama lengkap wajib diisi"));
    }
    if req.accepted_privacy_policy != Some(true) {
        return Err(AppError::bad_request(
            "Anda wajib menyetujui Kebijakan Privasi & Ketentuan Komunitas",
        ));
    }

    let id = Uuid::new_v4().to_string();
    let password_hash = hash_password(&req.password)?;
    let alumni_code = req
        .alumni_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    sqlx::query(
        r#"
        INSERT INTO users (
            id, email, password_hash, full_name, kunyah_or_nickname,
            gender, role, graduation_year, alumni_code,
            current_role, current_institution, city, province, country,
            headline
        ) VALUES (?, ?, ?, ?, ?, ?, 'alumni', ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&email)
    .bind(&password_hash)
    .bind(req.full_name.trim())
    .bind(req.kunyah_or_nickname.as_deref().map(str::trim))
    .bind(&gender)
    .bind(req.graduation_year)
    .bind(&alumni_code)
    .bind(req.current_role.as_deref().unwrap_or("").trim())
    .bind(req.current_institution.as_deref().unwrap_or("").trim())
    .bind(req.city.as_deref().unwrap_or("").trim())
    .bind(req.province.as_deref().unwrap_or("").trim())
    .bind(req.country.as_deref().unwrap_or("Indonesia").trim())
    .bind(format!("Alumni Angkatan {}", req.graduation_year))
    .execute(&state.db)
    .await?;

    let row: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    let token = issue_jwt(&row.id, &row.email, &row.role, &row.gender, &state.config.jwt_secret)?;
    let cookie = build_auth_cookie(&token, state.config.cookie_secure);
    let profile = user_row_to_profile_dto(&row, true, &row.gender, &row.id);

    Ok((
        StatusCode::CREATED,
        jar.add(cookie),
        Json(AuthResponse {
            token,
            user: profile,
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses((status = 200, description = "Login berhasil", body = AuthResponse))
)]
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<AuthResponse>)> {
    let email = req.email.trim().to_lowercase();
    let row: UserRow = sqlx::query_as("SELECT * FROM users WHERE email = ?")
        .bind(&email)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::unauthorized("Email atau kata sandi salah"))?;

    if row.is_active == 0 {
        return Err(AppError::forbidden("Akun Anda sedang dinonaktifkan"));
    }

    if !verify_password(&req.password, &row.password_hash) {
        return Err(AppError::unauthorized("Email atau kata sandi salah"));
    }

    let token = issue_jwt(&row.id, &row.email, &row.role, &row.gender, &state.config.jwt_secret)?;
    let cookie = build_auth_cookie(&token, state.config.cookie_secure);
    let profile = user_row_to_profile_dto(&row, true, &row.gender, &row.id);

    Ok((
        jar.add(cookie),
        Json(AuthResponse {
            token,
            user: profile,
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    responses((status = 200, description = "Logout berhasil", body = ApiMessage))
)]
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> AppResult<(CookieJar, Json<ApiMessage>)> {
    let cookie = build_logout_cookie(state.config.cookie_secure);
    Ok((
        jar.add(cookie),
        Json(ApiMessage {
            message: "Berhasil keluar dari sesi".to_string(),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "Auth",
    responses((status = 200, description = "Profil pengguna yang sedang masuk", body = AlumniProfileDto))
)]
pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<AlumniProfileDto>> {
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
