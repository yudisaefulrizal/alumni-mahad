-- ============================================================================
-- Skema Database SQLite: Jejaring Profesional Alumni Ma'had
-- Aturan:
--   - Peran: super_admin, admin_mahad, koordinator_angkatan, alumni
--   - Gender: ikhwan, akhwat (validasi privasi & adab lintas-gender di backend)
--   - Bebas dari modul donasi, crowdfunding, payment, atau promosi komersial
-- ============================================================================

-- 1. PENGGUNA & PROFIL ALUMNI
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY NOT NULL,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    full_name TEXT NOT NULL,
    kunyah_or_nickname TEXT,
    gender TEXT NOT NULL CHECK (gender IN ('ikhwan', 'akhwat')),
    role TEXT NOT NULL DEFAULT 'alumni' CHECK (role IN ('super_admin', 'admin_mahad', 'koordinator_angkatan', 'alumni')),
    graduation_year INTEGER NOT NULL,
    alumni_code TEXT UNIQUE,
    headline TEXT NOT NULL DEFAULT '',
    bio TEXT NOT NULL DEFAULT '',
    current_role TEXT NOT NULL DEFAULT '',
    current_institution TEXT NOT NULL DEFAULT '',
    city TEXT NOT NULL DEFAULT '',
    province TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT 'Indonesia',
    phone TEXT NOT NULL DEFAULT '',
    whatsapp TEXT NOT NULL DEFAULT '',
    telegram TEXT NOT NULL DEFAULT '',
    contact_visibility TEXT NOT NULL DEFAULT 'connections_same_gender'
        CHECK (contact_visibility IN ('same_gender_alumni', 'connections_same_gender', 'admin_only')),
    is_verified INTEGER NOT NULL DEFAULT 1,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_users_full_name ON users(full_name);
CREATE INDEX IF NOT EXISTS idx_users_graduation_year ON users(graduation_year);
CREATE INDEX IF NOT EXISTS idx_users_location ON users(country, province, city);
CREATE INDEX IF NOT EXISTS idx_users_gender ON users(gender);
CREATE INDEX IF NOT EXISTS idx_users_institution ON users(current_institution);
CREATE INDEX IF NOT EXISTS idx_users_role ON users(role);

-- Riwayat Hafalan & Sanad Keilmuan
CREATE TABLE IF NOT EXISTS alumni_tahfizh_sanad (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN ('tahfizh_quran', 'sanad_quran', 'sanad_kitab', 'qiraat')),
    title TEXT NOT NULL,
    juz_count INTEGER,
    teacher_name TEXT NOT NULL DEFAULT '',
    institution TEXT NOT NULL DEFAULT '',
    year_obtained INTEGER,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_tahfizh_user ON alumni_tahfizh_sanad(user_id);

-- Riwayat Pendidikan Lanjut
CREATE TABLE IF NOT EXISTS alumni_educations (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    institution_name TEXT NOT NULL,
    degree TEXT NOT NULL,
    field_of_study TEXT NOT NULL,
    country TEXT NOT NULL DEFAULT 'Indonesia',
    start_year INTEGER NOT NULL,
    end_year INTEGER,
    is_current INTEGER NOT NULL DEFAULT 0,
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_educations_user ON alumni_educations(user_id);

-- Riwayat Pengabdian & Profesi
CREATE TABLE IF NOT EXISTS alumni_experiences (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_title TEXT NOT NULL,
    organization_name TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN ('pengabdian', 'mengajar', 'dakwah', 'profesional', 'struktural')),
    city TEXT NOT NULL DEFAULT '',
    start_year INTEGER NOT NULL,
    end_year INTEGER,
    is_current INTEGER NOT NULL DEFAULT 0,
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_experiences_user ON alumni_experiences(user_id);

-- Keahlian (Skills)
CREATE TABLE IF NOT EXISTS skills (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE
);
CREATE INDEX IF NOT EXISTS idx_skills_name ON skills(name);

CREATE TABLE IF NOT EXISTS user_skills (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id TEXT NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    proficiency TEXT NOT NULL DEFAULT 'menengah' CHECK (proficiency IN ('dasar', 'menengah', 'mahir', 'ahli')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (user_id, skill_id)
);
CREATE INDEX IF NOT EXISTS idx_user_skills_user ON user_skills(user_id);
CREATE INDEX IF NOT EXISTS idx_user_skills_skill ON user_skills(skill_id);

-- 2. DIREKTORI DAI, PENGAJAR & LEMBAGA PENDIDIKAN ALUMNI
CREATE TABLE IF NOT EXISTS institutions (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN (
        'pondok_pesantren', 'mahad_tahfizh', 'sekolah_islam',
        'majelis_taklim', 'lembaga_dakwah', 'yayasan_pendidikan'
    )),
    city TEXT NOT NULL,
    province TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT 'Indonesia',
    address TEXT NOT NULL DEFAULT '',
    website TEXT NOT NULL DEFAULT '',
    official_contact TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    established_year INTEGER,
    created_by TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    is_verified INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_institutions_city ON institutions(city);
CREATE INDEX IF NOT EXISTS idx_institutions_category ON institutions(category);

CREATE TABLE IF NOT EXISTS institution_alumni (
    id TEXT PRIMARY KEY NOT NULL,
    institution_id TEXT NOT NULL REFERENCES institutions(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_in_institution TEXT NOT NULL CHECK (role_in_institution IN (
        'pimpinan', 'mudir', 'pengajar', 'dai', 'pengurus', 'alumni_aktif'
    )),
    since_year INTEGER,
    is_active INTEGER NOT NULL DEFAULT 1,
    UNIQUE (institution_id, user_id)
);
CREATE INDEX IF NOT EXISTS idx_inst_alumni_inst ON institution_alumni(institution_id);
CREATE INDEX IF NOT EXISTS idx_inst_alumni_user ON institution_alumni(user_id);

-- 3. LINIMASA KABAR & WAWASAN (FEED)
CREATE TABLE IF NOT EXISTS posts (
    id TEXT PRIMARY KEY NOT NULL,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN (
        'wawasan', 'catatan_kajian', 'kabar_studi', 'kiprah_dakwah', 'tanya_jawab'
    )),
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    tags TEXT NOT NULL DEFAULT '',
    likes_count INTEGER NOT NULL DEFAULT 0,
    comments_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_posts_created ON posts(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_posts_author ON posts(author_id);
CREATE INDEX IF NOT EXISTS idx_posts_category ON posts(category);

CREATE TABLE IF NOT EXISTS post_comments (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_post_comments_post ON post_comments(post_id, created_at);

CREATE TABLE IF NOT EXISTS post_likes (
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (post_id, user_id)
);

-- 4. JEJARING KONEKSI & REKOMENDASI KEAHLIAN
CREATE TABLE IF NOT EXISTS connections (
    id TEXT PRIMARY KEY NOT NULL,
    requester_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    addressee_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'accepted', 'rejected')),
    message TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    CHECK (requester_id <> addressee_id),
    UNIQUE (requester_id, addressee_id)
);
CREATE INDEX IF NOT EXISTS idx_connections_requester ON connections(requester_id, status);
CREATE INDEX IF NOT EXISTS idx_connections_addressee ON connections(addressee_id, status);

CREATE TABLE IF NOT EXISTS skill_endorsements (
    id TEXT PRIMARY KEY NOT NULL,
    user_skill_id TEXT NOT NULL REFERENCES user_skills(id) ON DELETE CASCADE,
    endorser_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    note TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (user_skill_id, endorser_id)
);
CREATE INDEX IF NOT EXISTS idx_endorsements_user_skill ON skill_endorsements(user_skill_id);

-- 5. PAPAN LOWONGAN & PENGAJAR
CREATE TABLE IF NOT EXISTS job_postings (
    id TEXT PRIMARY KEY NOT NULL,
    posted_by TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    institution_id TEXT REFERENCES institutions(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    role_type TEXT NOT NULL CHECK (role_type IN ('pengajar', 'dai', 'staf_lembaga', 'magang', 'muhaffizh')),
    target_gender TEXT NOT NULL CHECK (target_gender IN ('ikhwan', 'akhwat', 'keduanya')),
    location_city TEXT NOT NULL,
    location_province TEXT NOT NULL DEFAULT '',
    work_mode TEXT NOT NULL DEFAULT 'onsite' CHECK (work_mode IN ('onsite', 'hybrid', 'remote')),
    qualifications TEXT NOT NULL,
    description TEXT NOT NULL,
    application_instruction TEXT NOT NULL DEFAULT '',
    deadline TEXT,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_jobs_active ON job_postings(is_active, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_jobs_gender ON job_postings(target_gender);

CREATE TABLE IF NOT EXISTS job_applications (
    id TEXT PRIMARY KEY NOT NULL,
    job_id TEXT NOT NULL REFERENCES job_postings(id) ON DELETE CASCADE,
    applicant_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    cover_note TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'submitted' CHECK (status IN ('submitted', 'reviewed', 'shortlisted', 'accepted', 'declined')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (job_id, applicant_id)
);
CREATE INDEX IF NOT EXISTS idx_job_apps_job ON job_applications(job_id);
CREATE INDEX IF NOT EXISTS idx_job_apps_applicant ON job_applications(applicant_id);

-- 6. PROGRAM MENTORSHIP STUDI LANJUT & KARIER
CREATE TABLE IF NOT EXISTS mentorship_offers (
    id TEXT PRIMARY KEY NOT NULL,
    mentor_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_category TEXT NOT NULL CHECK (topic_category IN ('studi_lanjut', 'tahfizh_sanad', 'karier_dakwah', 'karier_profesional')),
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    max_mentees INTEGER NOT NULL DEFAULT 3,
    target_gender TEXT NOT NULL CHECK (target_gender IN ('ikhwan', 'akhwat')),
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_mentorship_offers_gender ON mentorship_offers(target_gender, is_active);

CREATE TABLE IF NOT EXISTS mentorship_requests (
    id TEXT PRIMARY KEY NOT NULL,
    offer_id TEXT NOT NULL REFERENCES mentorship_offers(id) ON DELETE CASCADE,
    mentee_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    goal_statement TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'accepted', 'completed', 'declined')),
    mentor_notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (offer_id, mentee_id)
);
CREATE INDEX IF NOT EXISTS idx_mentorship_req_offer ON mentorship_requests(offer_id);
CREATE INDEX IF NOT EXISTS idx_mentorship_req_mentee ON mentorship_requests(mentee_id);

-- 7. AGENDA KAJIAN, DAUROH & REUNI
CREATE TABLE IF NOT EXISTS events (
    id TEXT PRIMARY KEY NOT NULL,
    organizer_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    event_type TEXT NOT NULL CHECK (event_type IN ('kajian', 'dauroh', 'reuni', 'seminar', 'halaqah')),
    speaker TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL,
    location_name TEXT NOT NULL,
    city TEXT NOT NULL,
    is_online INTEGER NOT NULL DEFAULT 0,
    online_link TEXT NOT NULL DEFAULT '',
    target_gender TEXT NOT NULL DEFAULT 'terpisah_sesuai_adab'
        CHECK (target_gender IN ('ikhwan', 'akhwat', 'terpisah_sesuai_adab')),
    start_time TEXT NOT NULL,
    end_time TEXT,
    capacity INTEGER,
    rsvp_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_events_start ON events(start_time);

CREATE TABLE IF NOT EXISTS event_rsvps (
    id TEXT PRIMARY KEY NOT NULL,
    event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    attendance_status TEXT NOT NULL DEFAULT 'hadir' CHECK (attendance_status IN ('hadir', 'insyaallah', 'batal')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (event_id, user_id)
);
CREATE INDEX IF NOT EXISTS idx_event_rsvps_event ON event_rsvps(event_id);

-- 8. KABAR MA'HAD, PRESTASI & BERITA DUKA
CREATE TABLE IF NOT EXISTS announcements (
    id TEXT PRIMARY KEY NOT NULL,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN ('kabar_mahad', 'prestasi_alumni', 'berita_duka')),
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    content TEXT NOT NULL,
    related_alumni_id TEXT REFERENCES users(id) ON DELETE SET NULL,
    is_pinned INTEGER NOT NULL DEFAULT 0,
    published_at TEXT NOT NULL DEFAULT (datetime('now')),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_announcements_cat ON announcements(category, published_at DESC);

-- 9. FORUM DISKUSI WILAYAH & MINAT
CREATE TABLE IF NOT EXISTS forum_rooms (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    room_type TEXT NOT NULL CHECK (room_type IN ('wilayah', 'minat')),
    description TEXT NOT NULL,
    region_name TEXT NOT NULL DEFAULT '',
    created_by TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS forum_threads (
    id TEXT PRIMARY KEY NOT NULL,
    room_id TEXT NOT NULL REFERENCES forum_rooms(id) ON DELETE CASCADE,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    replies_count INTEGER NOT NULL DEFAULT 0,
    is_pinned INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_forum_threads_room ON forum_threads(room_id, updated_at DESC);

CREATE TABLE IF NOT EXISTS forum_replies (
    id TEXT PRIMARY KEY NOT NULL,
    thread_id TEXT NOT NULL REFERENCES forum_threads(id) ON DELETE CASCADE,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_forum_replies_thread ON forum_replies(thread_id, created_at);

-- 10. INFO PROGRAM RESMI MA'HAD (READ-ONLY BAGI ALUMNI) & SURVEI KIPRAH ALUMNI
CREATE TABLE IF NOT EXISTS mahad_programs (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    program_type TEXT NOT NULL CHECK (program_type IN (
        'pendaftaran_santri', 'beasiswa_alumni', 'kaderisasi_dai',
        'tahfizh_intensif', 'kerjasama_lembaga'
    )),
    description TEXT NOT NULL,
    schedule_info TEXT NOT NULL DEFAULT '',
    contact_official TEXT NOT NULL DEFAULT '',
    external_info_url TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 1,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS tracer_surveys (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    current_activity TEXT NOT NULL CHECK (current_activity IN (
        'mengajar', 'dakwah', 'kuliah_lanjut', 'profesional', 'wirausaha_pendidikan', 'lainnya'
    )),
    institution_name TEXT NOT NULL DEFAULT '',
    city TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT 'Indonesia',
    is_teaching_quran INTEGER NOT NULL DEFAULT 0,
    monthly_teaching_hours INTEGER NOT NULL DEFAULT 0,
    mahad_feedback TEXT NOT NULL DEFAULT '',
    suggestions TEXT NOT NULL DEFAULT '',
    submitted_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_tracer_user ON tracer_surveys(user_id, submitted_at DESC);
