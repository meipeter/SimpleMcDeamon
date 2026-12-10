use anyhow::{Error, Result, bail};
use std::path::{Path, PathBuf};
use tokio::process::Command;
#[derive(Debug, PartialEq)]
pub enum Serverstate {
    Stopped,
    Stopping,
    Running,
    Booting,
}

pub struct Server {
    server_jar_path: PathBuf,
    jvm_arg: Vec<String>,
    jar_arg: Vec<String>,
    state: Serverstate,
}

impl Server {
    pub fn new<P, I, S>(server_jar_path: P, jar_arg: I, jvm_arg: I, state: Serverstate) -> Self
    where
        P: Into<PathBuf>,
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self {
            server_jar_path: server_jar_path.into(),

            jvm_arg: jvm_arg
                .into_iter()
                .map(|s| s.as_ref().to_string())
                .collect(),
            jar_arg: jar_arg
                .into_iter()
                .map(|s| s.as_ref().to_string())
                .collect(),
            state,
        }
    }
    pub fn start(self: &mut Self) -> Result<()> {
        if self.state != Serverstate::Stopped {
            bail!("Sever cannot start,current state {:?}", self.state);
        }
        let mut cmd = Command::new("java")
            .current_dir(
                self.server_jar_path
                    .parent()
                    .ok_or(Error::msg("No parent folder for jar file"))?,
            )
            .args(self.jvm_arg.clone())
            .arg("-jar")
            .arg(
                self.server_jar_path
                    .file_name()
                    .ok_or(Error::msg("jar name doesn't exist"))?,
            )
            .spawn()?;
        let stdin = cmd.stdin.take().ok_or(Error::msg("stdin bind faill"))?;
        Ok(())
    }
}
