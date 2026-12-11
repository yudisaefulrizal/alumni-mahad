use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::{config::AppConfig, error::AppError};

pub const AUTH_COOKIE_NAME: &str = "mahad_alumni_token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    pub email: String,
    pub role: String,
    pub gender: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: String,
    #[allow(dead_code)]
    pub email: String,
    pub role: String,
    pub gender: String,
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == "super_admin" || self.role == "admin_mahad"
    }

    pub fn is_super_admin(&self) -> bool {
        self.role == "super_admin"
    }

    #[allow(dead_code)]
    pub fn is_coordinator_or_admin(&self) -> bool {
        self.is_admin() || self.role == "koordinator_angkatan"
    }
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Gagal memproses kata sandi: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let parsed = match PasswordHash::new(hash) {
        Ok(p) => p,
        Err(_) => return false,
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn issue_jwt(
    user_id: &str,
    email: &str,
    role: &str,
    gender: &str,
    secret: &str,
) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + Duration::days(7);
    let claims = JwtClaims {
        sub: user_id.to_string(),
        email: email.to_string(),
        role: role.to_string(),
        gender: gender.to_string(),
        iat: now.timestamp() as usize,
        exp: exp.timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Gagal membuat token: {e}")))
}

pub fn decode_jwt(token: &str, secret: &str) -> Result<JwtClaims, AppError> {
    decode::<JwtClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::unauthorized("Sesi tidak valid atau telah berakhir"))
}

pub fn build_auth_cookie(token: &str, secure: bool) -> Cookie<'static> {
    Cookie::build((AUTH_COOKIE_NAME, token.to_string()))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::days(7))
        .build()
}

pub fn build_logout_cookie(secure: bool) -> Cookie<'static> {
    Cookie::build((AUTH_COOKIE_NAME, ""))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(0))
        .build()
}

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: AppConfig,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // 1. Cek Authorization: Bearer <token> (untuk Mobile Flutter / API Client)
        let bearer_token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(|s| s.trim().to_string());

        // 2. Fallback ke HttpOnly Cookie (untuk Web SPA)
        let token = match bearer_token {
            Some(t) if !t.is_empty() => t,
            _ => {
                let jar = CookieJar::from_headers(&parts.headers);
                jar.get(AUTH_COOKIE_NAME)
                    .map(|c| c.value().to_string())
                    .ok_or_else(|| AppError::unauthorized("Silakan masuk terlebih dahulu"))?
            }
        };

        let claims = decode_jwt(&token, &state.config.jwt_secret)?;

        // Validasi status aktif & gender/role terbaru dari database
        let row: Option<(String, String, String, i64)> = sqlx::query_as(
            "SELECT email, role, gender, is_active FROM users WHERE id = ?",
        )
        .bind(&claims.sub)
        .fetch_optional(&state.db)
        .await?;

        let (email, role, gender, is_active) =
            row.ok_or_else(|| AppError::unauthorized("Akun tidak ditemukan"))?;

        if is_active == 0 {
            return Err(AppError::forbidden("Akun Anda sedang dinonaktifkan"));
        }

        Ok(AuthUser {
            id: claims.sub,
            email,
            role,
            gender,
        })
    }
}
