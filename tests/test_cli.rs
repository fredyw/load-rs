use anyhow::Result;
use assert_cmd::Command;
use predicates::prelude::predicate;
use std::net::SocketAddr;
use std::sync::mpsc;

mod common;

struct SyncMockServer {
    addr: SocketAddr,
    shutdown_tx: Option<mpsc::Sender<()>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl SyncMockServer {
    fn start() -> Self {
        let (ready_tx, ready_rx) = mpsc::channel();
        let (shutdown_tx, shutdown_rx) = mpsc::channel();

        let handle = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let server = common::run_mock_http_server().await.unwrap();
                let _ = ready_tx.send(server.addr);
                let _ = shutdown_rx.recv();
                drop(server);
            });
        });

        let addr = ready_rx.recv().unwrap();
        Self {
            addr,
            shutdown_tx: Some(shutdown_tx),
            handle: Some(handle),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }
}

impl Drop for SyncMockServer {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[test]
fn run_get() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args(["-n", "5", "-c", "2", "-X", "GET", &server.url("/get")]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_head() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args(["-n", "5", "-c", "2", "-X", "HEAD", &server.url("/get")]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_post() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_put() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "PUT",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/put"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_patch() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "PATCH",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/patch"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_delete() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "DELETE",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/delete"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_data_file() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-D",
        "tests/test_requests/test1.json",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_data_dir_sequential() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-i",
        "tests/test_requests",
        "-O",
        "sequential",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn run_data_dir_random() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-i",
        "tests/test_requests",
        "-O",
        "random",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Overview:"));

    Ok(())
}

#[test]
fn debug_get() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "GET",
        &server.url("/get"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_minimal_args() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args(["--debug", &server.url("/get")]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_head() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "HEAD",
        &server.url("/get"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_post() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_put() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "PUT",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/put"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_patch() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "PATCH",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/patch"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_delete() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "DELETE",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        &server.url("/delete"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_data_file() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-D",
        "tests/test_requests/test1.json",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_data_dir_sequential() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-i",
        "tests/test_requests",
        "-O",
        "sequential",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn debug_data_dir_random() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "--debug",
        "-n",
        "5",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-i",
        "tests/test_requests",
        "-O",
        "random",
        &server.url("/post"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("HTTP/1.1 200 OK"));

    Ok(())
}

#[test]
fn run_save_responses() -> Result<()> {
    let server = SyncMockServer::start();
    let output_file = std::env::temp_dir().join("load-rs-cli1.jsonl");
    let _ = std::fs::remove_file(&output_file);
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "3",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-d",
        "{\"message\":\"Hello, world!\"}",
        "-o",
        output_file.to_str().unwrap(),
        &server.url("/post"),
    ]);

    cmd.assert().success();

    assert!(output_file.exists());
    let content = std::fs::read_to_string(&output_file).unwrap();
    let lines: Vec<_> = content.lines().collect();
    assert_eq!(lines.len(), 3);
    let _ = std::fs::remove_file(&output_file);

    Ok(())
}

#[test]
fn run_data_dir_save_responses() -> Result<()> {
    let server = SyncMockServer::start();
    let output_file = std::env::temp_dir().join("load-rs-cli2.jsonl");
    let _ = std::fs::remove_file(&output_file);
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "3",
        "-c",
        "2",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-i",
        "tests/test_requests",
        "-O",
        "sequential",
        "-o",
        output_file.to_str().unwrap(),
        &server.url("/post"),
    ]);

    cmd.assert().success();

    assert!(output_file.exists());
    let content = std::fs::read_to_string(&output_file).unwrap();
    let lines: Vec<_> = content.lines().collect();
    assert_eq!(lines.len(), 3);
    let _ = std::fs::remove_file(&output_file);

    Ok(())
}

#[test]
fn run_manifest_save_responses() -> Result<()> {
    let server = SyncMockServer::start();
    let output_file = std::env::temp_dir().join("load-rs-cli3.jsonl");
    let _ = std::fs::remove_file(&output_file);
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "3",
        "-c",
        "2",
        "-X",
        "POST",
        "-m",
        "tests/test_manifests/requests.jsonl",
        "-O",
        "sequential",
        "-o",
        output_file.to_str().unwrap(),
        &server.url("/post"),
    ]);

    cmd.assert().success();

    assert!(output_file.exists());
    let content = std::fs::read_to_string(&output_file).unwrap();
    let lines: Vec<_> = content.lines().collect();
    assert_eq!(lines.len(), 3);
    let _ = std::fs::remove_file(&output_file);

    Ok(())
}

#[test]
fn run_unit_seconds() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "1",
        "-c",
        "1",
        "-X",
        "GET",
        "-u",
        "seconds",
        &server.url("/get"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Duration:"))
        .stdout(predicate::str::is_match(r"Duration:.*\d+\.\d{2}s.*")?);

    Ok(())
}

#[test]
fn run_json_output() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "1",
        "-c",
        "1",
        "-X",
        "GET",
        "--json",
        &server.url("/get"),
    ]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"success\": 1"))
        .stdout(predicate::str::contains("\"completed\": 1"));

    Ok(())
}

#[test]
fn run_duration_based() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args(["-z", "2s", "-c", "2", "-X", "GET", &server.url("/get")]);

    let now = std::time::Instant::now();
    cmd.assert().success();
    let elapsed = now.elapsed();

    // Should take around 2 seconds (plus some overhead)
    assert!(elapsed >= std::time::Duration::from_secs(2));

    Ok(())
}

#[test]
fn run_rate_limited() -> Result<()> {
    let server = SyncMockServer::start();
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args([
        "-n",
        "10",
        "-c",
        "2",
        "-r",
        "5",
        "-X",
        "GET",
        &server.url("/get"),
    ]);

    let now = std::time::Instant::now();
    cmd.assert().success();
    let elapsed = now.elapsed();

    // 10 requests at 5 RPS should take at least 2 seconds
    assert!(elapsed >= std::time::Duration::from_secs(2));

    Ok(())
}

#[test]
fn test_completion_bash() -> Result<()> {
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args(["--generate-completion", "bash"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("complete -F"));
    Ok(())
}

#[test]
fn test_completion_zsh() -> Result<()> {
    let mut cmd = Command::cargo_bin("load-rs")?;
    cmd.args(["--generate-completion", "zsh"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("#compdef load-rs"));
    Ok(())
}
