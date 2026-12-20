use anyhow::{Error, bail};

pub const DEFAULT_SOCKS_PROXY_PORT: u16 = 10808;
pub const DEFAULT_HTTP_PROXY_PORT: u16 = 10809;

#[derive(Debug, Clone)]
pub struct ServerProfile {
    pub proxy_port: u16,
    pub name: String,
    pub config_format: ConfigFormat,
    pub protocol: String,
    pub transport: String,
    pub security: String,
    pub raw_config: String,
}

#[derive(Debug, Clone)]
pub struct SavedServer {
    pub id: i64,
    pub sub_id: Option<i64>,
    pub created_at: i64,
    pub profile: ServerProfile,
}

#[derive(Debug, Clone)]
pub struct SubscriptionProfile {
    pub url: String,
    pub name: String,
    pub description: String,
    pub auto_reload: i16,
    pub traffic: i64,
    pub telegram: String,
    pub info: String,
    pub client_app: String,
    pub hwid: String,
    pub device: String,
    pub expired_at: i64,
}

#[derive(Debug, Clone)]
pub struct SavedSubscription {
    pub id: i64,
    pub created_at: i64,
    pub profile: SubscriptionProfile,
}

#[derive(Debug, Clone)]
pub struct SubscriptionGroup {
    pub subscription: SavedSubscription,
    pub servers: Vec<SavedServer>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigFormat {
    Link,
    Json,
}

impl ConfigFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Json => "json",
        }
    }
}

impl TryFrom<&str> for ConfigFormat {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "link" => Ok(Self::Link),
            "json" => Ok(Self::Json),
            _ => bail!("unknown config format: {value}"),
        }
    }
}

// TODO enam с командами страт, стоп и прочее
