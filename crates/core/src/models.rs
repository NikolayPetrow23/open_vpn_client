use anyhow::{bail, Error};

pub const DEFAULT_SOCKS_PROXY_PORT: u16 = 10808;
pub const DEFAULT_HTTP_PROXY_PORT: u16 = 10809;

pub struct SavedServer {
    pub id:         i64,
    pub sub_id:     i64,
    pub created_at: i64,
    pub profile:    ServerProfile,
}

#[derive(Debug, Clone)]
pub struct ServerProfile {
    pub proxy_port:    u16,
    pub server_name:   String,
    pub config_format: ConfigFormat,
    pub protocol:      String,
    pub transport:     String,
    pub security:      String,
    pub raw_config:    String,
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
           _ => bail!("Неизвестный формат конфига: {value}"),
       }
    }
}

// TODO enam с командами страт, стоп и прочее