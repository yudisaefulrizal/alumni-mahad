use axum::{extract::State, http::StatusCode, response::Html, Json};
use utoipa::OpenApi;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
    handlers::*,
    models::*,
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "API Alumni AL Yusro",
        version = "1.0.0",
        description = "REST API stateless untuk Web SPA & Mobile Flutter (dual auth: HttpOnly Cookie & Bearer JWT)."
    ),
    paths(
        auth_handler::register,
        auth_handler::login,
        auth_handler::logout,
        auth_handler::me,
        profile_handler::get_alumni_detail,
        profile_handler::update_my_profile,
        profile_handler::add_tahfizh_sanad,
        profile_handler::delete_tahfizh_sanad,
        profile_handler::add_education,
        profile_handler::add_experience,
        profile_handler::add_skill,
        directory_handler::search_alumni,
        institution_handler::list_institutions,
        institution_handler::create_institution,
        institution_handler::join_institution,
        feed_handler::list_posts,
        feed_handler::create_post,
        feed_handler::toggle_like_post,
        feed_handler::list_comments,
        feed_handler::create_comment,
        feed_handler::report_post,
        network_handler::list_connections,
        network_handler::request_connection,
        network_handler::respond_connection,
        network_handler::endorse_skill,
        job_handler::list_jobs,
        job_handler::create_job,
        job_handler::apply_job,
        mentorship_handler::list_mentorship_offers,
        mentorship_handler::create_mentorship_offer,
        mentorship_handler::request_mentorship,
        mentorship_handler::list_my_mentorship_requests,
        event_handler::list_events,
        event_handler::create_event,
        event_handler::rsvp_event,
        announcement_handler::list_announcements,
        announcement_handler::create_announcement,
        forum_handler::list_rooms,
        forum_handler::list_threads,
        forum_handler::create_thread,
        forum_handler::list_replies,
        forum_handler::create_reply,
        program_survey_handler::list_mahad_programs,
        program_survey_handler::create_mahad_program,
        program_survey_handler::list_my_surveys,
        program_survey_handler::submit_survey,
        upload_handler::upload_image,
    ),
    components(schemas(
        ApiMessage,
        AuthResponse,
        RegisterRequest,
        LoginRequest,
        AlumniProfileDto,
        AlumniDetailDto,
        UpdateProfileRequest,
        TahfizhSanadDto,
        CreateTahfizhSanadRequest,
        EducationDto,
        CreateEducationRequest,
        ExperienceDto,
        CreateExperienceRequest,
        UserSkillDto,
        AddSkillRequest,
        RegionDistributionDto,
        DirectoryResponse,
        InstitutionDto,
        CreateInstitutionRequest,
        PostDto,
        CreatePostRequest,
        PostCommentDto,
        CreateCommentRequest,
        ReportPostRequest,
        ReportPostResponse,
        ConnectionDto,
        CreateConnectionRequest,
        RespondConnectionRequest,
        EndorseSkillRequest,
        JobPostingDto,
        CreateJobRequest,
        ApplyJobRequest,
        MentorshipOfferDto,
        CreateMentorshipOfferRequest,
        RequestMentorshipPayload,
        MentorshipRequestDto,
        EventDto,
        CreateEventRequest,
        RsvpEventRequest,
        AnnouncementDto,
        CreateAnnouncementRequest,
        ForumRoomDto,
        ForumThreadDto,
        CreateForumThreadRequest,
        ForumReplyDto,
        CreateForumReplyRequest,
        MahadProgramDto,
        CreateMahadProgramRequest,
        TracerSurveyDto,
        SubmitTracerSurveyRequest,
        upload_handler::UploadImageResponse,
    ))
)]
pub struct ApiDoc;

pub async fn openapi_json(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<utoipa::openapi::OpenApi>> {
    if !state.config.enable_api_docs || !auth.is_admin() {
        return Err(AppError::not_found("Halaman tidak ditemukan"));
    }
    Ok(Json(ApiDoc::openapi()))
}

pub async fn docs_html(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<(StatusCode, Html<&'static str>)> {
    if !state.config.enable_api_docs || !auth.is_admin() {
        return Err(AppError::not_found("Halaman tidak ditemukan"));
    }
    Ok((
        StatusCode::OK,
        Html(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Dokumentasi API — Alumni AL Yusro</title>
  <style>
    body { font-family: system-ui, -apple-system, sans-serif; margin: 0; background: #f2f6fa; color: #142333; }
    header { background: #1873ba; color: #fff; padding: 1.25rem 2rem; border-bottom: 3px solid #e9b120; }
    header h1 { margin: 0; font-size: 1.35rem; }
    header p { margin: 0.35rem 0 0; opacity: 0.9; font-size: 0.9rem; }
    main { max-width: 1080px; margin: 1.5rem auto; padding: 0 1rem; }
    .toolbar { display: flex; gap: 0.75rem; margin-bottom: 1rem; align-items: center; }
    .badge { display: inline-block; padding: 0.2rem 0.55rem; border-radius: 6px; font-weight: 700; font-size: 0.75rem; text-transform: uppercase; }
    .GET { background: #dbeafe; color: #1e40af; }
    .POST { background: #dcfce7; color: #166534; }
    .PUT { background: #fef3c7; color: #92400e; }
    .DELETE { background: #fee2e2; color: #991b1b; }
    .card { background: #fff; border: 1px solid #d9e2dc; border-radius: 10px; padding: 0.9rem 1.1rem; margin-bottom: 0.75rem; }
    .path { font-family: ui-monospace, monospace; font-weight: 600; margin-left: 0.5rem; }
    .summary { margin: 0.4rem 0 0; color: #4b5563; font-size: 0.92rem; }
    a.btn { background: #1873ba; color: #fff; text-decoration: none; padding: 0.45rem 0.9rem; border-radius: 6px; font-size: 0.85rem; }
  </style>
</head>
<body>
  <header>
    <h1>API Alumni AL Yusro (v1)</h1>
    <p>Stateless REST API (HttpOnly Cookie &amp; Bearer JWT) — OpenAPI 3.0</p>
  </header>
  <main>
    <div class="toolbar">
      <a class="btn" href="/api/v1/openapi.json" target="_blank">Unduh OpenAPI JSON</a>
      <a class="btn" href="/">Kembali ke Aplikasi Web</a>
    </div>
    <div id="endpoints">Memuat spesifikasi OpenAPI...</div>
  </main>
  <script>
    fetch('/api/v1/openapi.json')
      .then(r => r.json())
      .then(spec => {
        const root = document.getElementById('endpoints');
        root.innerHTML = '';
        Object.entries(spec.paths || {}).forEach(([path, methods]) => {
          Object.entries(methods).forEach(([method, info]) => {
            const m = method.toUpperCase();
            const card = document.createElement('div');
            card.className = 'card';
            card.innerHTML = `
              <div><span class="badge ${m}">${m}</span><span class="path">${path}</span></div>
              <p class="summary">${info.description || info.summary || ''}</p>
            `;
            root.appendChild(card);
          });
        });
      });
  </script>
</body>
</html>"#,
    )))
}
