use anyhow::Context;
use serde_json::{self, Value, json};
use url::Url;

pub enum ConfigBuilder {}

impl ConfigBuilder {
    pub fn build_config(raw_link: &str, port_proxy: u16) -> anyhow::Result<String> {
        let parsed = Url::parse(raw_link).context("url has an invalid format")?;
        match parsed.scheme() {
            "vless" => Self::build_vless(&parsed, port_proxy),
            "hysteria" | "hy2" | "hysteria2" => Self::build_hysteria(&parsed, port_proxy),
            _ => anyhow::bail!("unsupported protocol scheme: {}", parsed.scheme()),
        }
    }

    fn build_vless(link: &Url, port_proxy: u16) -> anyhow::Result<String> {
        let vp = VlessParams::from_url(link)?;
        let outbound = vp.build_outbound();
        let full_config_value = ConfigTemplates::wrap_full_config(outbound, port_proxy);
        let config_string = serde_json::to_string_pretty(&full_config_value)
            .context("failed to serialize Xray configuration to JSON")?;
        Ok(config_string)
    }

    fn build_hysteria(link: &Url, port_proxy: u16) -> anyhow::Result<String> {
        let hp = HysteriaParams::from_url(link)?;
        let outbound = hp.build_outbound();
        let full_config_value = ConfigTemplates::wrap_full_config(outbound, port_proxy);
        let config_string = serde_json::to_string_pretty(&full_config_value)
            .context("failed to serialize Xray configuration to JSON")?;
        Ok(config_string)
    }
}

enum ConfigTemplates {}

impl ConfigTemplates {
    fn inbounds(port: u16) -> Value {
        json!({
            "tag": "mixed-in",
            "port": port,
            "listen": "127.0.0.1",
            "protocol": "mixed",
            "settings": {
                "auth": "noauth",
                "udp": true,
            },
            "sniffing": {
                "enabled": true,
                "destOverride": ["http", "tls", "quic"],
            }
        })
    }

    fn wrap_full_config(outbounds: Value, port_proxy: u16) -> Value {
        json!({
            "log": {
                "loglevel": "warning"
            },
            "inbounds": [Self::inbounds(port_proxy)],
            "outbounds": [
                outbounds,
                {
                    "tag": "direct",
                    "protocol": "freedom",
                },
                {
                    "tag": "block",
                    "protocol": "blackhole",
                }
            ],
            "routing": {
                "domainStrategy": "AsIs",
                "rules": [
                    {
                        "type": "field",
                        "ip": ["geoip:private"],
                        "outboundTag": "direct",
                    }
                ]
            }
        })
    }
}

struct VlessParams {
    id: String,
    address: String,
    port: u16,
    encryption: String,
    flow: String,
    security: String,
    server_name: String,
    fingerprint: String,
    public_key: String,
    short_id: String,
    transport: String,
    spider_x: String,
    alpn: String,
    service_name: String,
    host: String,
    path: String,
    mode: String,
}

impl VlessParams {
    fn from_url(link: &Url) -> anyhow::Result<Self> {
        let id = link.username();
        anyhow::ensure!(!id.is_empty(), "missing user UUID in VLESS link");
        let address = link
            .host_str()
            .context("missing server address in VLESS link")?;
        let port = link.port().context("missing server port in VLESS link")?;
        let mut encryption = String::from("none");
        let mut flow = String::new();
        let mut security = String::from("none");
        let mut server_name = String::new();
        let mut fingerprint = String::from("chrome");
        let mut public_key = String::new();
        let mut short_id = String::new();
        let mut transport = String::from("tcp");
        let mut spider_x = String::from("/");
        let mut alpn = String::new();
        let mut service_name = String::new();
        let mut host = String::new();
        let mut path = String::new();
        let mut mode = String::new();
        for (key, value) in link.query_pairs() {
            match key.as_bytes() {
                b"encryption" => encryption = value.into_owned(),
                b"flow" => flow = value.into_owned(),
                b"security" => security = value.into_owned(),
                b"sni" => server_name = value.into_owned(),
                b"fp" => fingerprint = value.into_owned(),
                b"pbk" => public_key = value.into_owned(),
                b"sid" => short_id = value.into_owned(),
                b"type" => transport = value.into_owned(),
                b"spx" => spider_x = value.into_owned(),
                b"alpn" => alpn = value.into_owned(),
                b"serviceName" => service_name = value.into_owned(),
                b"host" => host = value.into_owned(),
                b"path" => path = value.into_owned(),
                b"mode" => mode = value.into_owned(),
                _ => {}
            }
        }
        if security == "reality" {
            anyhow::ensure!(
                !public_key.is_empty(),
                "missing public key (pbk) in VLESS REALITY link"
            );
            anyhow::ensure!(
                !server_name.is_empty(),
                "missing server name (sni) in VLESS REALITY link"
            );
        }
        if transport != "tcp" {
            flow.clear()
        }
        if transport == "grpc" {
            anyhow::ensure!(
                !service_name.is_empty(),
                "missing serviceName in VLESS gRPC link"
            );
        }
        Ok(Self {
            id: id.to_string(),
            address: address.to_string(),
            port,
            encryption,
            flow,
            security,
            server_name,
            fingerprint,
            public_key,
            short_id,
            transport,
            spider_x,
            alpn,
            service_name,
            host,
            path,
            mode,
        })
    }
    fn stream_settings(&self) -> Value {
        let mut stream_settings = json!({
            "network": self.transport,
            "security": self.security,
        });
        if self.security == "reality" {
            stream_settings["realitySettings"] = json!({
                "fingerprint": self.fingerprint,
                "publicKey": self.public_key,
                "serverName": self.server_name,
                "shortId": self.short_id,
                "spiderX": self.spider_x,
                "show": false,
            });
        } else if self.security == "tls" {
            stream_settings["tlsSettings"] = json!({
                "serverName": if !self.server_name.is_empty() { self.server_name.as_str() } else { self.address.as_str() },
                "allowInsecure": false,
                "fingerprint": self.fingerprint,
                "alpn": if !self.alpn.is_empty() { self.alpn.split(",").map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>() } else { vec![] },
            })
        }
        match self.transport.as_str() {
            "ws" => {
                stream_settings["wsSettings"] = json!({
                    "path": if !self.path.is_empty() { self.path.as_str() } else { "/" },
                    "headers": {
                        "Host": if !self.host.is_empty() { self.host.as_str() } else { "" },
                    },
                })
            }
            "grpc" => {
                stream_settings["grpcSettings"] = json!({
                    "serviceName": self.service_name,
                    "multiMode": self.mode == "multi",
                })
            }
            "xhttp" => {
                stream_settings["xhttpSettings"] = json!({
                    "host": if !self.host.is_empty() { self.host.as_str() } else { "" },
                    "path": if !self.path.is_empty() { self.path.as_str() } else { "/" },
                })
            }
            "tcp" | _ => {}
        }
        stream_settings
    }

    fn build_outbound(&self) -> Value {
        json!({
            "tag": "proxy",
            "protocol": "vless",
            "settings": {
                "vnext": [
                    {
                        "address": self.address,
                        "port": self.port,
                        "users": [
                            {
                                "id": self.id,
                                "encryption": self.encryption,
                                "flow": self.flow,
                            }
                        ]
                    }
                ]
            },
            "streamSettings": self.stream_settings(),
        })
    }
}

struct HysteriaParams {
    password: String,
    address: String,
    port: u16,
    server_name: String,
    obfuscation: String,
    obfuscation_pass: String,
    insecure: bool,
    upmbps: String,
    downmbps: String,
}

impl HysteriaParams {
    fn from_url(link: &Url) -> anyhow::Result<Self> {
        let username = link.username();
        anyhow::ensure!(
            !username.is_empty(),
            "missing user password in Hysteria link"
        );
        let auth = if let Some(password) = link.password() {
            format!("{}:{}", username, password)
        } else {
            username.to_string()
        };
        let address = link
            .host_str()
            .context("missing server address in Hysteria link")?;
        let port = link.port().unwrap_or(443);
        let mut server_name = String::new();
        let mut obfuscation = String::new();
        let mut obfuscation_pass = String::new();
        let mut insecure = String::new();
        let mut upmbps = String::new();
        let mut downmbps = String::new();
        for (key, value) in link.query_pairs() {
            match key.as_bytes() {
                b"sni" => server_name = value.into_owned(),
                b"obfs" => obfuscation = value.into_owned(),
                b"obfs-password" => obfuscation_pass = value.into_owned(),
                b"insecure" => insecure = value.into_owned(),
                b"upmbps" => upmbps = value.into_owned(),
                b"downmbps" => downmbps = value.into_owned(),
                _ => {}
            }
        }
        if obfuscation == "salamander" {
            anyhow::ensure!(
                !obfuscation_pass.is_empty(),
                "missing obfs-password for salamander"
            );
        }
        Ok(Self {
            password: auth,
            address: address.to_string(),
            port,
            server_name,
            obfuscation,
            obfuscation_pass,
            insecure: insecure == "1" || insecure == "true",
            upmbps,
            downmbps,
        })
    }

    fn stream_settings(&self) -> Value {
        let mut stream_settings = json!({
            "network": "hysteria",
            "security": "tls",
            "tlsSettings": {
                "serverName": if !self.server_name.is_empty() { self.server_name.as_str() } else { self.address.as_str() },
                "allowInsecure": self.insecure,
                "alpn": ["h3"],
            },
            "hysteriaSettings": {
                "version": 2,
                "auth": self.password,
                "congestion": "brutal",
            },
        });
        if !self.upmbps.is_empty() {
            stream_settings["hysteriaSettings"]["up"] = json!(format!("{} mbps", self.upmbps))
        }
        if !self.downmbps.is_empty() {
            stream_settings["hysteriaSettings"]["down"] = json!(format!("{} mbps", self.downmbps))
        }
        if self.obfuscation == "salamander" {
            stream_settings["finalmask"] = json!({
                "udp": [
                    {
                        "type": "salamander",
                        "settings": {
                            "password": self.obfuscation_pass,
                        },
                    },
                ]
            })
        }
        stream_settings
    }

    fn build_outbound(&self) -> Value {
        json!({
            "tag": "proxy",
            "protocol": "hysteria",
            "settings": {
                "version": 2,
                "address": self.address,
                "port": self.port
            },
            "streamSettings": self.stream_settings(),
        })
    }
}
