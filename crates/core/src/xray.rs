use anyhow::{self, Context};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::SyncSender;
use std::thread;

use crate::manager::XrayControl;

pub enum LogLine {
    StdOut(String),
    StdErr(String),
}

pub struct Xray {
    child: Option<Child>,
    tx: SyncSender<LogLine>,
    bin_path: PathBuf,
}

impl Xray {
    fn get_current_path_file() -> Result<PathBuf, io::Error> {
        std::env::current_exe()?
            .parent()
            .map(|dir| dir.join("bin").join("xray"))
            .filter(|p| p.exists())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "xray binary not found in bin directory",
                )
            })
    }

    fn is_running(&mut self) -> anyhow::Result<bool> {
        let Some(child) = &mut self.child else {
            return Ok(false);
        };
        if child.try_wait()?.is_some() {
            self.child = None;
            return Ok(false);
        };
        Ok(true)
    }

    fn spawn_log_reader<R, F>(pipe: R, tx: SyncSender<LogLine>, wrap: F)
    where
        R: Read + Send + 'static,
        F: Fn(String) -> LogLine + Send + 'static,
    {
        thread::spawn(move || {
            let reader = BufReader::new(pipe);
            for line in reader.lines().map_while(Result::ok) {
                if tx.send(wrap(line)).is_err() {
                    break;
                }
            }
        });
    }

    pub fn new(tx: SyncSender<LogLine>) -> anyhow::Result<Self> {
        let bin_path = Self::get_current_path_file()?;
        Ok(Self {
            child: None,
            tx,
            bin_path,
        })
    }
}

impl XrayControl for Xray {
    fn start(&mut self, path_config_file: &Path) -> anyhow::Result<()> {
        if self.is_running()? {
            return Ok(());
        }
        let mut child = Command::new(&self.bin_path)
            .arg("run")
            .arg("-c")
            .arg(path_config_file)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("failed to spawn xray at {}", self.bin_path.display()))?;
        if let Some(stdout) = child.stdout.take() {
            Self::spawn_log_reader(stdout, self.tx.clone(), LogLine::StdOut);
        }
        if let Some(stderr) = child.stderr.take() {
            Self::spawn_log_reader(stderr, self.tx.clone(), LogLine::StdErr);
        }
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) -> anyhow::Result<()> {
        let Some(mut child) = self.child.take() else {
            return Ok(());
        };
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        let _ = child.kill();
        child.wait()?;
        Ok(())
    }
}

impl Drop for Xray {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
