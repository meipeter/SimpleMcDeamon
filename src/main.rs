use anyhow::Result;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

use crate::server::Server;
use crate::server::Serverstate::Stopped;
mod server;
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let server = Arc::new(Server::new(
        "./fabric-server-mc.26.3-loader.0.20.1-launcher.1.1.2.jar",
        ["nogui"],
        ["-xmx4G"],
        Stopped,
    ));

    //     let mut cmd = Command::new("java")
    //         .args(&[
    //             "-jar",
    //             "./fabric-server-mc.26.3-loader.0.20.1-launcher.1.1.2.jar",
    //         ])
    //         .current_dir("./Server")
    //         .stdin(Stdio::piped())
    //         .stdout(Stdio::piped())
    //         .spawn()?;
    //     let mut stdin = cmd.stdin.take().unwrap();
    //     let mut stdout = cmd.stdout.take().unwrap();
    //     let write_task = tokio::spawn(async move {
    //         stdin.write_all(b"say hello\n").await.unwrap();
    //         // 同样的，在不需要更多输入时 drop(stdin) 以发送 EOF
    //     });
    //
    //     let read_task = tokio::spawn(async move {
    //         let mut reader = BufReader::new(stdout);
    //         let mut line = String::new();
    //         while reader.read_line(&mut line).await.unwrap() > 0 {
    //             println!("收到: {}", line.trim());
    //             line.clear();
    //         }
    //     });
    //     cmd.wait().await?;
    Ok(())
}
