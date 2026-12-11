mod auth;
mod config;
mod db;
mod error;
mod handlers;
mod models;
mod openapi;
mod privacy;

use std::net::SocketAddr;
use std::path::PathBuf;

use axum::{
    extract::DefaultBodyLimit,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde_json::{json, Value};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    auth::AppState,
    config::AppConfig,
    handlers::{
        announcement_handler, auth_handler, directory_handler, event_handler, feed_handler,
        forum_handler, institution_handler, job_handler, mentorship_handler, network_handler,
        profile_handler, program_survey_handler, upload_handler,
    },
};

async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "alumni-mahad",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,alumni_mahad=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();
    let pool = db::init_db(&config).await?;
    let port = config.port;
    let web_dir = PathBuf::from(&config.web_dir);
    let index_file = web_dir.join("index.html");

    let state = AppState { db: pool, config };

    let api_routes = Router::new()
        .route("/health", get(health_check))
        .route("/openapi.json", get(openapi::openapi_json))
        // Auth
        .route("/auth/register", post(auth_handler::register))
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/logout", post(auth_handler::logout))
        .route("/auth/me", get(auth_handler::me))
        // 1. Profil & Riwayat Alumni
        .route("/alumni/:id", get(profile_handler::get_alumni_detail))
        .route("/profile", put(profile_handler::update_my_profile))
        .route("/profile/tahfizh-sanad", post(profile_handler::add_tahfizh_sanad))
        .route(
            "/profile/tahfizh-sanad/:id",
            delete(profile_handler::delete_tahfizh_sanad),
        )
        .route("/profile/educations", post(profile_handler::add_education))
        .route("/profile/experiences", post(profile_handler::add_experience))
        .route("/profile/skills", post(profile_handler::add_skill))
        // 2. Pencarian & Peta Sebaran Alumni
        .route("/directory/alumni", get(directory_handler::search_alumni))
        // 3. Direktori Lembaga Pendidikan & Dakwah
        .route(
            "/institutions",
            get(institution_handler::list_institutions).post(institution_handler::create_institution),
        )
        .route("/institutions/:id/join", post(institution_handler::join_institution))
        // 4. Linimasa Kabar & Wawasan
        .route(
            "/feed",
            get(feed_handler::list_posts).post(feed_handler::create_post),
        )
        .route("/feed/:id/like", post(feed_handler::toggle_like_post))
        .route("/feed/:id/report", post(feed_handler::report_post))
        .route(
            "/feed/:id/comments",
            get(feed_handler::list_comments).post(feed_handler::create_comment),
        )
        // 5. Jejaring Koneksi & Rekomendasi Keahlian
        .route(
            "/network/connections",
            get(network_handler::list_connections).post(network_handler::request_connection),
        )
        .route(
            "/network/connections/:id",
            put(network_handler::respond_connection),
        )
        .route(
            "/network/skills/:user_skill_id/endorse",
            post(network_handler::endorse_skill),
        )
        // 6. Papan Lowongan & Pengajar
        .route(
            "/jobs",
            get(job_handler::list_jobs).post(job_handler::create_job),
        )
        .route("/jobs/:id/apply", post(job_handler::apply_job))
        // 7. Program Mentorship
        .route(
            "/mentorships",
            get(mentorship_handler::list_mentorship_offers)
                .post(mentorship_handler::create_mentorship_offer),
        )
        .route(
            "/mentorships/:id/request",
            post(mentorship_handler::request_mentorship),
        )
        .route(
            "/mentorships/my-requests",
            get(mentorship_handler::list_my_mentorship_requests),
        )
        // 8. Agenda Kajian, Dauroh & Reuni
        .route(
            "/events",
            get(event_handler::list_events).post(event_handler::create_event),
        )
        .route("/events/:id/rsvp", post(event_handler::rsvp_event))
        // 9. Kabar Ma'had, Prestasi & Berita Duka
        .route(
            "/announcements",
            get(announcement_handler::list_announcements)
                .post(announcement_handler::create_announcement),
        )
        // 10. Forum Diskusi Wilayah & Minat
        .route("/forums/rooms", get(forum_handler::list_rooms))
        .route(
            "/forums/rooms/:room_id/threads",
            get(forum_handler::list_threads).post(forum_handler::create_thread),
        )
        .route(
            "/forums/threads/:thread_id/replies",
            get(forum_handler::list_replies).post(forum_handler::create_reply),
        )
        // 11. Info Program Resmi Ma'had & Survei Kiprah Alumni
        .route(
            "/mahad-programs",
            get(program_survey_handler::list_mahad_programs)
                .post(program_survey_handler::create_mahad_program),
        )
        .route("/surveys/my", get(program_survey_handler::list_my_surveys))
        .route("/surveys", post(program_survey_handler::submit_survey))
        // 12. Upload Media (Auto-resize maks 1920px & konversi JPEG)
        .route(
            "/uploads/image",
            post(upload_handler::upload_image).layer(DefaultBodyLimit::max(16 * 1024 * 1024)),
        );

    let static_service = ServeDir::new(&web_dir).fallback(ServeFile::new(index_file));
    let uploads_service = ServeDir::new("data/uploads");

    let app = Router::new()
        .nest("/api/v1", api_routes)
        .nest_service("/uploads", uploads_service)
        .route("/docs", get(openapi::docs_html))
        .fallback_service(static_service)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!(
        "Server Jejaring Alumni Ma'had berjalan pada http://{} (WEB_DIR={})",
        addr,
        web_dir.display()
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
