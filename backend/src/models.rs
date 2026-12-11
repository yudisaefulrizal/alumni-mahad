use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiMessage {
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub token: String,
    pub user: AlumniProfileDto,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
    pub kunyah_or_nickname: Option<String>,
    /// "ikhwan" atau "akhwat"
    pub gender: String,
    pub graduation_year: i64,
    pub alumni_code: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub country: Option<String>,
    pub current_role: Option<String>,
    pub current_institution: Option<String>,
    pub accepted_privacy_policy: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, FromRow)]
pub struct UserRow {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub full_name: String,
    pub kunyah_or_nickname: Option<String>,
    pub gender: String,
    pub role: String,
    pub graduation_year: i64,
    pub alumni_code: Option<String>,
    pub headline: String,
    pub bio: String,
    pub current_role: String,
    pub current_institution: String,
    pub city: String,
    pub province: String,
    pub country: String,
    pub phone: String,
    pub whatsapp: String,
    pub telegram: String,
    pub contact_visibility: String,
    pub is_verified: i64,
    pub is_active: i64,
    pub avatar_url: String,
    pub created_at: String,
    #[allow(dead_code)]
    pub updated_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AlumniProfileDto {
    pub id: String,
    pub full_name: String,
    pub kunyah_or_nickname: Option<String>,
    pub gender: String,
    pub role: String,
    pub graduation_year: i64,
    pub alumni_code: Option<String>,
    pub headline: String,
    pub bio: String,
    pub current_role: String,
    pub current_institution: String,
    pub city: String,
    pub province: String,
    pub country: String,
    pub contact_visibility: String,
    pub is_verified: bool,
    pub can_view_contact: bool,
    pub can_connect: bool,
    pub avatar_url: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub telegram: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AlumniDetailDto {
    pub profile: AlumniProfileDto,
    pub tahfizh_sanad: Vec<TahfizhSanadDto>,
    pub educations: Vec<EducationDto>,
    pub experiences: Vec<ExperienceDto>,
    pub skills: Vec<UserSkillDto>,
    pub connection_status: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProfileRequest {
    pub full_name: Option<String>,
    pub kunyah_or_nickname: Option<String>,
    pub headline: Option<String>,
    pub bio: Option<String>,
    pub current_role: Option<String>,
    pub current_institution: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub country: Option<String>,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub telegram: Option<String>,
    pub contact_visibility: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct TahfizhSanadDto {
    pub id: String,
    pub user_id: String,
    pub category: String,
    pub title: String,
    pub juz_count: Option<i64>,
    pub teacher_name: String,
    pub institution: String,
    pub year_obtained: Option<i64>,
    pub notes: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTahfizhSanadRequest {
    pub category: String,
    pub title: String,
    pub juz_count: Option<i64>,
    pub teacher_name: Option<String>,
    pub institution: Option<String>,
    pub year_obtained: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct EducationDto {
    pub id: String,
    pub user_id: String,
    pub institution_name: String,
    pub degree: String,
    pub field_of_study: String,
    pub country: String,
    pub start_year: i64,
    pub end_year: Option<i64>,
    pub is_current: i64,
    pub description: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEducationRequest {
    pub institution_name: String,
    pub degree: String,
    pub field_of_study: String,
    pub country: Option<String>,
    pub start_year: i64,
    pub end_year: Option<i64>,
    pub is_current: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ExperienceDto {
    pub id: String,
    pub user_id: String,
    pub role_title: String,
    pub organization_name: String,
    pub category: String,
    pub city: String,
    pub start_year: i64,
    pub end_year: Option<i64>,
    pub is_current: i64,
    pub description: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateExperienceRequest {
    pub role_title: String,
    pub organization_name: String,
    pub category: String,
    pub city: Option<String>,
    pub start_year: i64,
    pub end_year: Option<i64>,
    pub is_current: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct UserSkillDto {
    pub user_skill_id: String,
    pub skill_id: String,
    pub skill_name: String,
    pub proficiency: String,
    pub endorsements_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddSkillRequest {
    pub skill_name: String,
    pub proficiency: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct RegionDistributionDto {
    pub country: String,
    pub province: String,
    pub city: String,
    pub alumni_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectoryResponse {
    pub items: Vec<AlumniProfileDto>,
    pub distribution: Vec<RegionDistributionDto>,
    pub total: i64,
}

// 3. Lembaga Pendidikan & Dakwah
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct InstitutionDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub city: String,
    pub province: String,
    pub country: String,
    pub address: String,
    pub website: String,
    pub official_contact: String,
    pub description: String,
    pub established_year: Option<i64>,
    pub created_by: String,
    pub alumni_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateInstitutionRequest {
    pub name: String,
    pub category: String,
    pub city: String,
    pub province: Option<String>,
    pub country: Option<String>,
    pub address: Option<String>,
    pub website: Option<String>,
    pub official_contact: Option<String>,
    pub description: Option<String>,
    pub established_year: Option<i64>,
    pub my_role: Option<String>,
}

// 4. Linimasa (Feed)
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PostDto {
    pub id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_gender: String,
    pub author_avatar_url: String,
    pub author_graduation_year: i64,
    pub author_headline: String,
    pub category: String,
    pub title: String,
    pub content: String,
    pub image_url: String,
    pub tags: String,
    pub likes_count: i64,
    pub comments_count: i64,
    pub reports_count: i64,
    pub liked_by_me: i64,
    pub reported_by_me: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePostRequest {
    pub category: String,
    pub title: String,
    pub content: String,
    pub image_url: Option<String>,
    pub tags: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PostCommentDto {
    pub id: String,
    pub post_id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_gender: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCommentRequest {
    pub content: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReportPostRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReportPostResponse {
    pub message: String,
    pub deleted: bool,
    pub reports_count: i64,
}

// 5. Koneksi & Rekomendasi
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ConnectionDto {
    pub id: String,
    pub requester_id: String,
    pub addressee_id: String,
    pub peer_id: String,
    pub peer_name: String,
    pub peer_headline: String,
    pub peer_city: String,
    pub peer_graduation_year: i64,
    pub status: String,
    pub message: String,
    pub is_incoming: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateConnectionRequest {
    pub addressee_id: String,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RespondConnectionRequest {
    pub status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EndorseSkillRequest {
    pub note: Option<String>,
}

// 6. Lowongan & Pengajar
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct JobPostingDto {
    pub id: String,
    pub posted_by: String,
    pub poster_name: String,
    pub institution_id: Option<String>,
    pub institution_name: Option<String>,
    pub title: String,
    pub role_type: String,
    pub target_gender: String,
    pub location_city: String,
    pub location_province: String,
    pub work_mode: String,
    pub qualifications: String,
    pub description: String,
    pub application_instruction: String,
    pub deadline: Option<String>,
    pub is_active: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateJobRequest {
    pub institution_id: Option<String>,
    pub title: String,
    pub role_type: String,
    pub target_gender: String,
    pub location_city: String,
    pub location_province: Option<String>,
    pub work_mode: Option<String>,
    pub qualifications: String,
    pub description: String,
    pub application_instruction: Option<String>,
    pub deadline: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ApplyJobRequest {
    pub cover_note: String,
}

// 7. Mentorship
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MentorshipOfferDto {
    pub id: String,
    pub mentor_id: String,
    pub mentor_name: String,
    pub mentor_headline: String,
    pub mentor_graduation_year: i64,
    pub topic_category: String,
    pub title: String,
    pub description: String,
    pub max_mentees: i64,
    pub target_gender: String,
    pub is_active: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateMentorshipOfferRequest {
    pub topic_category: String,
    pub title: String,
    pub description: String,
    pub max_mentees: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RequestMentorshipPayload {
    pub goal_statement: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MentorshipRequestDto {
    pub id: String,
    pub offer_id: String,
    pub offer_title: String,
    pub mentee_id: String,
    pub mentee_name: String,
    pub mentor_name: String,
    pub goal_statement: String,
    pub status: String,
    pub mentor_notes: String,
    pub created_at: String,
}

// 8. Agenda Kajian, Dauroh & Reuni
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct EventDto {
    pub id: String,
    pub organizer_id: String,
    pub organizer_name: String,
    pub title: String,
    pub event_type: String,
    pub speaker: String,
    pub description: String,
    pub location_name: String,
    pub city: String,
    pub is_online: i64,
    pub online_link: String,
    pub target_gender: String,
    pub start_time: String,
    pub end_time: Option<String>,
    pub capacity: Option<i64>,
    pub rsvp_count: i64,
    pub my_rsvp_status: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEventRequest {
    pub title: String,
    pub event_type: String,
    pub speaker: Option<String>,
    pub description: String,
    pub location_name: String,
    pub city: String,
    pub is_online: Option<bool>,
    pub online_link: Option<String>,
    pub target_gender: Option<String>,
    pub start_time: String,
    pub end_time: Option<String>,
    pub capacity: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsvpEventRequest {
    pub attendance_status: String,
}

// 9. Kabar Ma'had, Prestasi & Berita Duka
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AnnouncementDto {
    pub id: String,
    pub author_id: String,
    pub author_name: String,
    pub category: String,
    pub title: String,
    pub summary: String,
    pub content: String,
    pub related_alumni_id: Option<String>,
    pub is_pinned: i64,
    pub published_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAnnouncementRequest {
    pub category: String,
    pub title: String,
    pub summary: String,
    pub content: String,
    pub related_alumni_id: Option<String>,
    pub is_pinned: Option<bool>,
}

// 10. Forum Diskusi Wilayah & Minat
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ForumRoomDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub room_type: String,
    pub description: String,
    pub region_name: String,
    pub threads_count: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ForumThreadDto {
    pub id: String,
    pub room_id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_gender: String,
    pub title: String,
    pub content: String,
    pub replies_count: i64,
    pub is_pinned: i64,
    pub created_at: String,
    #[allow(dead_code)]
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateForumThreadRequest {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ForumReplyDto {
    pub id: String,
    pub thread_id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_gender: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateForumReplyRequest {
    pub content: String,
}

// 11. Info Program Resmi Ma'had & Survei Kiprah Alumni
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MahadProgramDto {
    pub id: String,
    pub title: String,
    pub program_type: String,
    pub description: String,
    pub schedule_info: String,
    pub contact_official: String,
    pub external_info_url: String,
    pub is_active: i64,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateMahadProgramRequest {
    pub title: String,
    pub program_type: String,
    pub description: String,
    pub schedule_info: Option<String>,
    pub contact_official: Option<String>,
    pub external_info_url: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct TracerSurveyDto {
    pub id: String,
    pub user_id: String,
    pub current_activity: String,
    pub institution_name: String,
    pub city: String,
    pub country: String,
    pub is_teaching_quran: i64,
    pub monthly_teaching_hours: i64,
    pub mahad_feedback: String,
    pub suggestions: String,
    pub submitted_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SubmitTracerSurveyRequest {
    pub current_activity: String,
    pub institution_name: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub is_teaching_quran: Option<bool>,
    pub monthly_teaching_hours: Option<i64>,
    pub mahad_feedback: Option<String>,
    pub suggestions: Option<String>,
}
