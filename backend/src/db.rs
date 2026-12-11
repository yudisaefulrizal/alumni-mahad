use std::path::Path;
use std::str::FromStr;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    SqlitePool,
};
use uuid::Uuid;

use crate::config::AppConfig;

pub async fn init_db(config: &AppConfig) -> Result<SqlitePool, Box<dyn std::error::Error>> {
    ensure_sqlite_dir(&config.database_url)?;

    let connect_opts = SqliteConnectOptions::from_str(&config.database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_millis(5000));

    let pool = SqlitePoolOptions::new()
        .max_connections(10)
        .connect_with(connect_opts)
        .await?;

    // Pastikan PRAGMA aktif di seluruh koneksi
    sqlx::query("PRAGMA journal_mode = WAL;")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA synchronous = NORMAL;")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA busy_timeout = 5000;")
        .execute(&pool)
        .await?;

    // Migrasi otomatis
    sqlx::migrate!("./migrations").run(&pool).await?;

    // Seeding super_admin awal & data dasar jika database kosong
    seed_initial_data(&pool, config).await?;

    Ok(pool)
}

fn ensure_sqlite_dir(database_url: &str) -> Result<(), std::io::Error> {
    if let Some(raw_path) = database_url.strip_prefix("sqlite://") {
        let clean = raw_path.split('?').next().unwrap_or(raw_path);
        if clean != ":memory:" && !clean.is_empty() {
            let path = Path::new(clean);
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
        }
    } else {
        std::fs::create_dir_all("data")?;
    }
    Ok(())
}

async fn seed_initial_data(
    pool: &SqlitePool,
    config: &AppConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let user_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    if user_count.0 == 0 {
        let admin_id = Uuid::new_v4().to_string();
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(config.admin_password.as_bytes(), &salt)
            .map_err(|e| format!("Gagal hash password admin: {e}"))?
            .to_string();

        sqlx::query(
            r#"
            INSERT INTO users (
                id, email, password_hash, full_name, kunyah_or_nickname,
                gender, role, graduation_year, alumni_code, headline, bio,
                current_role, current_institution, city, province, country,
                contact_visibility, is_verified, is_active
            ) VALUES (?, ?, ?, ?, 'Admin Ma''had', 'ikhwan', 'super_admin', 2010, 'ALM-0001',
                'Administrator Sistem Jejaring Alumni Ma''had',
                'Pengelola resmi sistem jejaring profesional alumni Ma''had.',
                'Mudir Sistem & Jaringan Alumni', 'Ma''had Tahfizh Al Yusro',
                'Bogor', 'Jawa Barat', 'Indonesia',
                'admin_only', 1, 1)
            "#,
        )
        .bind(&admin_id)
        .bind(&config.admin_email)
        .bind(&password_hash)
        .bind(&config.admin_name)
        .execute(pool)
        .await?;

        tracing::info!(
            "Akun super_admin awal berhasil dibuat ({})",
            config.admin_email
        );

        // Seed skills awal
        let default_skills = [
            ("Tahfizh Al-Qur'an", "tahfizh-alquran"),
            ("Sanad Qira'at", "sanad-qiraat"),
            ("Bahasa Arab", "bahasa-arab"),
            ("Fiqih & Ushul Fiqih", "fiqih-ushul-fiqih"),
            ("Pendidikan Islam", "pendidikan-islam"),
            ("Dakwah & Retorika", "dakwah-retorika"),
            ("Manajemen Pesantren", "manajemen-pesantren"),
            ("Teknologi Informasi", "teknologi-informasi"),
        ];
        for (name, slug) in default_skills {
            let sid = Uuid::new_v4().to_string();
            let _ = sqlx::query("INSERT OR IGNORE INTO skills (id, name, slug) VALUES (?, ?, ?)")
                .bind(sid)
                .bind(name)
                .bind(slug)
                .execute(pool)
                .await;
        }

        // Seed ruang forum awal
        let default_rooms = [
            (
                "Bogor & Jawa Barat",
                "wilayah-bogor-jabar",
                "wilayah",
                "Koordinasi alumni di sekitar Ma'had Tahfizh Al Yusro (Bogor & Jawa Barat).",
                "Bogor & Jawa Barat",
            ),
            (
                "Jabodetabek & Sekitarnya",
                "wilayah-jabodetabek",
                "wilayah",
                "Koordinasi alumni, kajian wilayah, dan silaturahmi alumni di Jabodetabek.",
                "Jabodetabek",
            ),
            (
                "Jawa Tengah & DIY",
                "wilayah-jateng-diy",
                "wilayah",
                "Forum alumni Ma'had yang berdomisili atau mengabdi di Jawa Tengah & DIY.",
                "Jawa Tengah & DIY",
            ),
            (
                "Timur Tengah & Luar Negeri",
                "wilayah-luar-negeri",
                "wilayah",
                "Ruang komunikasi alumni yang sedang menempuh studi atau bertugas di luar negeri.",
                "Internasional",
            ),
            (
                "Halaqah Pengajar & Mudir Ma'had",
                "minat-pengajar-mudir",
                "minat",
                "Berbagi kurikulum, manajemen tahfizh, dan metode pengajaran kitab.",
                "",
            ),
            (
                "Persiapan Studi Lanjut & Beasiswa",
                "minat-studi-lanjut",
                "minat",
                "Diskusi persiapan beasiswa S1/S2/S3 dalam dan luar negeri.",
                "",
            ),
        ];
        for (name, slug, rtype, desc, region) in default_rooms {
            let rid = Uuid::new_v4().to_string();
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO forum_rooms (id, name, slug, room_type, description, region_name, created_by) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(rid)
            .bind(name)
            .bind(slug)
            .bind(rtype)
            .bind(desc)
            .bind(region)
            .bind(&admin_id)
            .execute(pool)
            .await;
        }

        // Seed info program resmi Ma'had (read-only bagi alumni)
        let programs = [
            (
                "Penerimaan Santri Baru & Kaderisasi Dai",
                "pendaftaran_santri",
                "Informasi resmi jadwal penerimaan santri baru Ma'had serta jalur rekomendasi dari alumni.",
                "Gelombang 1: Januari - Maret | Gelombang 2: April - Juni",
                "Sekretariat Ma'had (Kantor Pusat)",
            ),
            (
                "Program Kaderisasi Pengajar Tahfizh Bersanad",
                "tahfizh_intensif",
                "Program dauroh intensif pengambilan sanad Matan Jazariyah dan Tuhfatul Athfal bagi alumni pengajar.",
                "Setiap Libur Semester (Juli & Desember)",
                "Lajnah Al-Qur'an Ma'had",
            ),
        ];
        for (title, ptype, desc, sched, contact) in programs {
            let pid = Uuid::new_v4().to_string();
            let _ = sqlx::query(
                "INSERT INTO mahad_programs (id, title, program_type, description, schedule_info, contact_official, is_active) VALUES (?, ?, ?, ?, ?, ?, 1)",
            )
            .bind(pid)
            .bind(title)
            .bind(ptype)
            .bind(desc)
            .bind(sched)
            .bind(contact)
            .execute(pool)
            .await;
        }
    }

    Ok(())
}
