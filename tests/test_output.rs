use load_rs::{HttpMethod, LoadTestRunner, SaveMode, Stats};
use std::fs;

mod common;

#[tokio::test]
async fn test_output_dir_saves_headers_for_success() {
    let server = common::run_mock_http_server().await.unwrap();
    let output_file = std::env::temp_dir().join("tmp_output_success.jsonl");
    let _ = fs::remove_file(&output_file);

    let runner = LoadTestRunner::builder(server.url("/get"), 1, 1)
        .stats(Stats::All)
        .build()
        .await
        .unwrap();

    runner
        .run(HttpMethod::Get, None, None, Some(&output_file), |_| {})
        .await
        .unwrap();

    assert!(output_file.exists());

    let content = fs::read_to_string(&output_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    assert!(json.get("headers").is_some());
    assert!(json.get("body").is_some());
    assert!(json.get("status").is_some());
    assert_eq!(json.get("status").unwrap(), 200);

    fs::remove_file(&output_file).unwrap();
}

#[tokio::test]
async fn test_output_dir_saves_headers_for_failure() {
    let server = common::run_mock_http_server().await.unwrap();
    let output_file = std::env::temp_dir().join("tmp_output_failure.jsonl");
    let _ = fs::remove_file(&output_file);

    let runner = LoadTestRunner::builder(server.url("/status/404"), 1, 1)
        .stats(Stats::All)
        .build()
        .await
        .unwrap();

    runner
        .run(HttpMethod::Get, None, None, Some(&output_file), |_| {})
        .await
        .unwrap();

    assert!(output_file.exists());

    let content = fs::read_to_string(&output_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    assert!(json.get("headers").is_some());
    assert!(json.get("body").is_some());
    assert!(json.get("status").is_some());
    assert_eq!(json.get("status").unwrap(), 404);

    fs::remove_file(&output_file).unwrap();
}

#[tokio::test]
async fn test_output_dir_save_mode_headers_only() {
    let server = common::run_mock_http_server().await.unwrap();
    let output_file = std::env::temp_dir().join("tmp_output_headers.jsonl");
    let _ = fs::remove_file(&output_file);

    let runner = LoadTestRunner::builder(server.url("/get"), 1, 1)
        .stats(Stats::All)
        .save_mode(SaveMode::Headers)
        .build()
        .await
        .unwrap();

    runner
        .run(HttpMethod::Get, None, None, Some(&output_file), |_| {})
        .await
        .unwrap();

    let content = fs::read_to_string(&output_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    assert!(json.get("headers").is_some());
    assert!(json.get("body").is_none());
    assert!(json.get("status").is_some());

    fs::remove_file(&output_file).unwrap();
}

#[tokio::test]
async fn test_output_dir_save_mode_body_only() {
    let server = common::run_mock_http_server().await.unwrap();
    let output_file = std::env::temp_dir().join("tmp_output_body.jsonl");
    let _ = fs::remove_file(&output_file);

    let runner = LoadTestRunner::builder(server.url("/get"), 1, 1)
        .stats(Stats::All)
        .save_mode(SaveMode::Body)
        .build()
        .await
        .unwrap();

    runner
        .run(HttpMethod::Get, None, None, Some(&output_file), |_| {})
        .await
        .unwrap();

    let content = fs::read_to_string(&output_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    assert!(json.get("headers").is_none());
    assert!(json.get("body").is_some());
    assert!(json.get("status").is_some());
    assert_eq!(json.get("status").unwrap(), 200);

    fs::remove_file(&output_file).unwrap();
}

#[tokio::test]
async fn test_output_saves_error_response_jsonl() {
    let output_file = std::env::temp_dir().join("tmp_output_error.jsonl");
    let _ = fs::remove_file(&output_file);

    // Bind and immediately drop a listener to get a guaranteed-closed local port.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let closed_addr = listener.local_addr().unwrap();
    drop(listener);

    let runner = LoadTestRunner::builder(format!("http://{closed_addr}/get"), 1, 1)
        .stats(Stats::All)
        .timeout(2)
        .build()
        .await
        .unwrap();

    let result = runner
        .run(HttpMethod::Get, None, None, Some(&output_file), |_| {})
        .await
        .unwrap();

    assert_eq!(result.failures, 1);
    let content = fs::read_to_string(&output_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    assert_eq!(json.get("iteration").unwrap(), 1);
    assert!(json.get("error").is_some());
    assert!(json.get("duration").is_some());

    fs::remove_file(&output_file).unwrap();
}

#[tokio::test]
async fn test_output_dir_manifest_correlation() {
    let server = common::run_mock_http_server().await.unwrap();
    let output_file = std::env::temp_dir().join("tmp_output_manifest.jsonl");
    let _ = fs::remove_file(&output_file);

    let manifest_path = std::env::current_dir()
        .unwrap()
        .join("tests")
        .join("test_manifests")
        .join("names.jsonl");

    let runner = LoadTestRunner::builder(server.url(""), 3, 1)
        .stats(Stats::All)
        .build()
        .await
        .unwrap();

    runner
        .run_from_manifest(
            HttpMethod::Get,
            &manifest_path,
            load_rs::Order::Sequential,
            Some(&output_file),
            |_| {},
        )
        .await
        .unwrap();

    let content = fs::read_to_string(&output_file).unwrap();
    let lines: Vec<_> = content.lines().collect();
    assert_eq!(lines.len(), 3);

    let json1: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(json1.get("name").unwrap(), "login_request");

    let json2: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(json2.get("name").unwrap(), "search_request");

    let json3: serde_json::Value = serde_json::from_str(lines[2]).unwrap();
    assert_eq!(json3.get("name").unwrap(), "line-3");

    fs::remove_file(&output_file).unwrap();
}
