use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub web_dir: String,
    pub cookie_secure: bool,
    pub enable_api_docs: bool,
    pub admin_email: String,
    pub admin_password: String,
    pub admin_name: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(8101);

        let database_url =
            env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data/alumni.db".to_string());

        let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| {
            "mahad_alumni_default_jwt_secret_change_in_production_2026".to_string()
        });

        let web_dir = env::var("WEB_DIR").unwrap_or_else(|_| "../web".to_string());

        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let enable_api_docs = env::var("ENABLE_API_DOCS")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let admin_email =
            env::var("ADMIN_EMAIL").unwrap_or_else(|_| "admin@mahad.id".to_string());
        let admin_password =
            env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "AdminMahad2026!".to_string());
        let admin_name =
            env::var("ADMIN_NAME").unwrap_or_else(|_| "Mudir Sistem Ma'had".to_string());

        Self {
            port,
            database_url,
            jwt_secret,
            web_dir,
            cookie_secure,
            enable_api_docs,
            admin_email,
            admin_password,
            admin_name,
        }
    }
}
