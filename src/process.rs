use crate::Job;
use anyhow::{Context, Result, bail, ensure};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub fn command(tool: &str) -> Command {
    let mut c = Command::new(tool);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}
fn drain(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (send, recv) = mpsc::channel();
    thread::spawn(move || {
        let mut out = Vec::new();
        let _ = pipe.by_ref().take(65536).read_to_end(&mut out);
        let _ = std::io::copy(&mut pipe, &mut std::io::sink());
        let _ = send.send(out);
    });
    recv
}
pub type Feed = Box<dyn FnOnce(std::process::ChildStdin) -> Result<String> + Send>;
pub fn run(job: &Job, cmd: Command, feed: Option<Feed>, seconds: u64) -> Result<(String, String)> {
    monitor(job, cmd, feed, seconds, || {})
}
pub fn monitor(
    job: &Job,
    mut cmd: Command,
    feed: Option<Feed>,
    seconds: u64,
    mut tick: impl FnMut(),
) -> Result<(String, String)> {
    let tool = cmd.get_program().to_string_lossy().into_owned();
    if feed.is_some() {
        cmd.stdin(Stdio::piped());
    }
    job.check()?;
    let mut child = cmd.spawn().with_context(|| msg!("start_tool", tool))?;
    let out = drain(child.stdout.take().unwrap());
    let err = drain(child.stderr.take().unwrap());
    let writer = feed.map(|f| {
        let stdin = child.stdin.take().unwrap();
        thread::spawn(move || f(stdin))
    });
    let start = Instant::now();
    let mut last = start;
    loop {
        if let Some(status) = child.try_wait()? {
            let result = writer
                .map(|w| w.join().map_err(|_| anyhow::anyhow!("writer"))?)
                .transpose()?
                .unwrap_or_default();
            let bytes = out.recv_timeout(Duration::from_secs(2)).context("pipe")?;
            let stderr = err.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
            let msg = String::from_utf8_lossy(&stderr);
            if !status.success() {
                let reason = if tool.contains("ffprobe") {
                    "probe_error"
                } else if msg.contains("offline")
                    || msg.contains("not found") && msg.contains("device")
                    || msg.contains("closed")
                {
                    "disconnected"
                } else if msg.contains("unauthorized") {
                    "authorize"
                } else if msg.contains("Permission denied") || msg.contains("Read-only") {
                    "permission"
                } else if msg.contains("File exists") {
                    "exists"
                } else if msg.contains("No such file") || msg.contains("can't cd") {
                    "missing"
                } else if msg.contains("space") {
                    "storage_full"
                } else {
                    "adb_error"
                };
                bail!(reason)
            }
            return Ok((String::from_utf8(bytes)?, result));
        }
        if job.check().is_err() || start.elapsed() > Duration::from_secs(seconds) {
            let _ = child.kill();
            let _ = child.wait();
            job.check()?;
            bail!(msg!("timeout", tool))
        }
        if last.elapsed() >= Duration::from_millis(300) {
            tick();
            last = Instant::now();
        }
        thread::sleep(Duration::from_millis(25));
    }
}
pub fn probe(job: &Job, tool: &str, v: &crate::library::Video) -> Result<()> {
    let mut c = command(tool);
    c.args([
        "-v",
        "error",
        "-protocol_whitelist",
        "file",
        "-select_streams",
        "V:0",
        "-show_entries",
        "stream=codec_name,width,height:format=duration",
        "-of",
        "json",
    ])
    .arg(&v.path);
    let data: serde_json::Value = serde_json::from_str(&run(job, c, None, 60)?.0)?;
    let stream = &data["streams"][0];
    ensure!(
        stream["codec_name"]
            .as_str()
            .is_some_and(|s| s != "unknown")
            && ["width", "height"]
                .iter()
                .all(|k| stream[k].as_u64().unwrap_or(0) > 0),
        "stream"
    );
    let duration = data["format"]["duration"]
        .as_str()
        .and_then(|d| d.parse::<f64>().ok());
    ensure!(
        duration.is_some_and(|d| d.is_finite() && d > 0.),
        "duration"
    );
    Ok(())
}
pub fn pair_input(code: String) -> Feed {
    Box::new(move |mut input| {
        writeln!(input, "{code}")?;
        Ok(String::new())
    })
}
