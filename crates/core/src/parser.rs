use anyhow::Context;
use serde::{self, Deserialize};
use serde_json::value::RawValue;
use serde_json::{self};
use url::Url;
use urlencoding::{self};

use crate::models::{ConfigFormat, DEFAULT_SOCKS_PROXY_PORT, ServerProfile};

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum JsonConfigInput<'a> {
    #[serde(borrow)]
    Single(&'a RawValue),
    #[serde(borrow)]
    List(Vec<&'a RawValue>),
}

impl<'a> JsonConfigInput<'a> {
    pub fn into_vec(self) -> Vec<&'a RawValue> {
        match self {
            Self::Single(item) => vec![item],
            Self::List(item) => item,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct ServerConfig {
    inbounds: Vec<Inbound>,
    outbounds: Vec<Outbound>,
    remarks: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Inbound {
    port: u16,
    protocol: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Outbound {
    protocol: String,
    stream_settings: Option<StreamSettings>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct StreamSettings {
    network: String,
    security: String,
}

pub enum ParserConfig {}

impl ParserConfig {
    fn parse_single_link(raw_link: &str) -> anyhow::Result<ServerProfile> {
        let parsed = Url::parse(raw_link).context("url has an invalid format")?;
        let protocol = parsed.scheme();
        if !matches!(
            protocol,
            "vless"
                | "vmess"
                | "trojan"
                | "shadowsocks"
                | "ss"
                | "hysteria2"
                | "hy2"
                | "wireguard"
                | "masque"
        ) {
            anyhow::bail!("link format is not valid")
        }
        let name = if let Some(frag) = parsed.fragment() {
            urlencoding::decode(frag)
                .map(|i| i.into_owned())
                .unwrap_or_else(|_| frag.to_string())
        } else {
            String::from("Empty")
        };
        let name = if name.trim().is_empty() {
            String::from("Empty")
        } else {
            name
        };
        let mut transport = String::from("tcp");
        let mut security = String::from("none");
        for (key, value) in parsed.query_pairs() {
            if key == "type" {
                transport = value.into_owned();
            } else if key == "security" {
                security = value.into_owned();
            }
        }
        Ok(ServerProfile {
            proxy_port: 10808,
            name,
            config_format: ConfigFormat::Link,
            protocol: protocol.to_string(),
            transport,
            security,
            raw_config: raw_link.to_string(),
        })
    }

    fn parse_single_config_json(
        config: ServerConfig,
        raw_config: &str,
    ) -> anyhow::Result<ServerProfile> {
        let http_port = config
            .inbounds
            .iter()
            .find(|i| i.protocol == "http" && i.port != 0)
            .map(|i| i.port);
        let socks_port = config
            .inbounds
            .iter()
            .find(|i| i.protocol == "socks" && i.port != 0)
            .map(|i| i.port);
        let proxy_port = http_port.or(socks_port).unwrap_or(10808);
        let outbound = config
            .outbounds
            .into_iter()
            .find(|i| {
                matches!(
                    i.protocol.as_str(),
                    "vless"
                        | "vmess"
                        | "trojan"
                        | "shadowsocks"
                        | "hysteria"
                        | "wireguard"
                        | "masque"
                )
            })
            .context("outbound JSON config block has been entered incorrectly")?;
        let stream_settings = outbound.stream_settings.unwrap_or_default();
        Ok(ServerProfile {
            proxy_port,
            name: config
                .remarks
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| String::from("Empty")),
            config_format: ConfigFormat::Json,
            protocol: outbound.protocol,
            transport: stream_settings.network,
            security: stream_settings.security,
            raw_config: raw_config.to_string(),
        })
    }

    fn parse_configs_json(raw_configs: &str) -> anyhow::Result<Vec<ServerProfile>> {
        let raw_json: JsonConfigInput = serde_json::from_str(raw_configs)
            .context("failed to convert JSON to a JsonConfigInput struct")?;
        let mut profiles = Vec::new();
        for raw_item in raw_json.into_vec() {
            let cfg: ServerConfig = serde_json::from_str(raw_item.get())
                .context("failed to parse server config fields")?;
            profiles.push(Self::parse_single_config_json(cfg, raw_item.get())?);
        }
        Ok(profiles)
    }

    fn parse_links(raw_links: &str) -> anyhow::Result<Vec<ServerProfile>> {
        let mut profiles = Vec::new();
        for raw in raw_links.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            profiles.push(Self::parse_single_link(line)?);
        }
        Ok(profiles)
    }

    pub fn parse(raw_string: &str) -> anyhow::Result<Vec<ServerProfile>> {
        let trimmed = raw_string.trim();
        if trimmed.starts_with("{") || trimmed.starts_with("[") {
            let profiles = Self::parse_configs_json(trimmed)?;
            return Ok(profiles);
        }
        let profiles = Self::parse_links(trimmed)?;
        Ok(profiles)
    }
}
