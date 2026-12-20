use anyhow::{self, Context};
use sysproxy::Sysproxy;

use crate::manager::ProxyControl;

pub struct Proxy {
    sys_proxy: Sysproxy,
}

impl Proxy {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Default for Proxy {
    fn default() -> Self {
        Self {
            sys_proxy: Sysproxy {
                enable: false,
                host: "127.0.0.1".into(),
                port: 0,
                bypass: "localhost,127.0.0.1,*.local,192.168.0.0/16".into(),
            },
        }
    }
}

impl ProxyControl for Proxy {
    fn start(&mut self, sys_proxy_port: u16) -> anyhow::Result<()> {
        if self.sys_proxy.enable && self.sys_proxy.port == sys_proxy_port {
            return Ok(());
        }
        let mut candidate = self.sys_proxy.clone();
        candidate.enable = true;
        candidate.port = sys_proxy_port;
        candidate
            .set_system_proxy()
            .with_context(|| format!("failed to set system proxy on port {}", sys_proxy_port))?;
        self.sys_proxy = candidate;
        Ok(())
    }

    fn stop(&mut self) -> anyhow::Result<()> {
        if !self.sys_proxy.enable && self.sys_proxy.port == 0 {
            return Ok(());
        }
        let mut candidate = self.sys_proxy.clone();
        candidate.enable = false;
        candidate.port = 0;
        candidate.set_system_proxy().with_context(|| {
            format!(
                "failed to unset system proxy on port {}",
                self.sys_proxy.port
            )
        })?;
        self.sys_proxy = candidate;
        Ok(())
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
