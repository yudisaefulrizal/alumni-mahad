use sqlx::SqlitePool;

use crate::{auth::AuthUser, error::AppError};

/// Validasi adab & privasi lintas-gender untuk melihat kontak pribadi.
/// Kontak pribadi (email, phone, whatsapp, telegram) TIDAK PERNAH dibuka ke lawan jenis.
pub async fn can_view_private_contact(
    pool: &SqlitePool,
    viewer: &AuthUser,
    target_id: &str,
    target_gender: &str,
    target_visibility: &str,
) -> Result<bool, AppError> {
    if viewer.id == target_id {
        return Ok(true);
    }
    if viewer.is_super_admin() {
        return Ok(true);
    }
    // Aturan ketat adab Ma'had: kontak pribadi tidak pernah dibuka lintas-gender
    if viewer.gender != target_gender {
        return Ok(false);
    }

    match target_visibility {
        "same_gender_alumni" => Ok(true),
        "connections_same_gender" => {
            let connected: (i64,) = sqlx::query_as(
                r#"
                SELECT COUNT(*) FROM connections
                WHERE status = 'accepted'
                  AND ((requester_id = ? AND addressee_id = ?) OR (requester_id = ? AND addressee_id = ?))
                "#,
            )
            .bind(&viewer.id)
            .bind(target_id)
            .bind(target_id)
            .bind(&viewer.id)
            .fetch_one(pool)
            .await?;
            Ok(connected.0 > 0)
        }
        "admin_only" => Ok(viewer.is_admin() && viewer.gender == target_gender),
        _ => Ok(false),
    }
}

/// Pastikan interaksi sosial langsung (koneksi, endorsement, mentorship) hanya terjadi sesama gender.
pub fn ensure_same_gender_interaction(
    actor_gender: &str,
    target_gender: &str,
    action_label: &str,
) -> Result<(), AppError> {
    if actor_gender != target_gender {
        return Err(AppError::forbidden(format!(
            "Sesuai adab & privasi komunitas Ma'had, {action_label} hanya diperkenankan antar-alumni sesama jenis ({actor_gender})"
        )));
    }
    Ok(())
}
