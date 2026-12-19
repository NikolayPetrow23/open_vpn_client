use std::path;
use anyhow::{self};

pub trait ProxyControl {
    fn start(&mut self, sys_proxy_port: u16) -> anyhow::Result<()>;
    fn stop(&mut self) -> anyhow::Result<()>;
}

pub trait XrayControl {
    fn start(&mut self, path_config_file: &path::Path) -> anyhow::Result<()>;
    fn stop(&mut self) -> anyhow::Result<()>;
}

pub struct VpnManager<P: ProxyControl, X: XrayControl> {
    proxy: P,
    xray:  X,
}

impl<P, X> VpnManager<P, X>
    where
        P: ProxyControl,
        X: XrayControl,
{
    pub fn connect(&mut self, path_config_file: &path::Path, port: u16) -> anyhow::Result<()> {
        self.xray.start(path_config_file)?;
        self.proxy.start(port)
            .inspect_err(|_| {let _ = self.xray.stop();})?;
        Ok(())
    }

    pub fn disconnect(&mut self) -> anyhow::Result<()> {
        let proxy_res = self.proxy.stop();
        let xray_res = self.xray.stop();
        proxy_res?;
        xray_res?;
        Ok(())
    }

    pub fn new(p: P, x: X) -> Self {
        Self{proxy: p, xray: x}
    }
}

impl<P, X>  Drop for VpnManager<P, X>
    where
        P: ProxyControl,
        X: XrayControl,
{
    fn drop(&mut self) {
        let _ = self.disconnect();
    }
}

// impl<P, X> VpnManagerControl for VpnManager<P, X>
//     where
//         P: ProxyControl,
//         X: XrayControl,
// {
//     fn connect(&mut self, path_config_file: &path::Path) -> error::Result<()> {
//         self.xray.start(path_config_file)?;
//         self.proxy.start(10808)?;
//         Ok(())
//     }
//
//     fn disconnect(&mut self) -> error::Result<bool> {
//         self.xray.stop()?;
//         self.proxy.stop()?;
//         Ok(true)
//     }
// }