use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub client_url: String,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub storage_encryption_key: Option<String>,
    #[allow(dead_code)]
    pub google_client_id: Option<String>,
    pub logo_dev_publishable_key: Option<String>,
    pub vapid_public_key: Option<String>,
    pub vapid_private_key: Option<String>,
    pub vapid_subject: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, env::VarError> {
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(5000);

        let client_url = env::var("CLIENT_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
        let database_url = env::var("DATABASE_URL")?;
        let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
        let jwt_secret = env::var("JWT_SECRET")?;
        let storage_encryption_key = env::var("STORAGE_ENCRYPTION_KEY").ok();
        let google_client_id = env::var("GOOGLE_CLIENT_ID").ok();
        let logo_dev_publishable_key = env::var("LOGO_DEV_PUBLISHABLE_KEY").ok();
        let vapid_public_key = env::var("VAPID_PUBLIC_KEY").ok().filter(|s| !s.trim().is_empty());
        let vapid_private_key = env::var("VAPID_PRIVATE_KEY").ok().filter(|s| !s.trim().is_empty());
        let vapid_subject = env::var("VAPID_SUBJECT").ok().filter(|s| !s.trim().is_empty());

        Ok(Self {
            port,
            client_url,
            database_url,
            redis_url,
            jwt_secret,
            storage_encryption_key,
            google_client_id,
            logo_dev_publishable_key,
            vapid_public_key,
            vapid_private_key,
            vapid_subject,
        })
    }
}
