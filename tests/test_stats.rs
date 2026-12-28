use load_rs::Body::Data;
use load_rs::{HttpMethod, LoadTestRunner, Stats};
use reqwest::header::HeaderMap;

mod common;

#[tokio::test]
async fn run_success_stats() {
    let server = common::run_mock_http_server().await.unwrap();

    // Successful requests with `Stats::Success`.
    let runner = LoadTestRunner::builder(server.url("/post"), 5, 2)
        .stats(Stats::Success)
        .build()
        .await
        .unwrap();

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    let result = runner
        .run(
            HttpMethod::Post,
            Some(headers),
            Some(Data("{\"message\": \"hello\"}".into())),
            None,
            |_| {},
        )
        .await
        .unwrap();

    assert_eq!(result.success, 5);
    assert_eq!(result.failures, 0);
    assert_eq!(result.completed, 5);
    assert!(result.p50 > Default::default());
    assert!(result.p90 > Default::default());
    assert!(result.p95 > Default::default());
    assert!(result.avg > Default::default());

    // Failed requests with `Stats::Success`.
    let runner = LoadTestRunner::builder(server.url("/post"), 5, 2)
        .stats(Stats::Success)
        .build()
        .await
        .unwrap();

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    let result = runner
        .run(
            HttpMethod::Post,
            Some(headers),
            Some(Data("hello".into())),
            None,
            |_| {},
        )
        .await
        .unwrap();

    assert_eq!(result.success, 0);
    assert_eq!(result.failures, 5);
    assert_eq!(result.completed, 5);
    assert_eq!(result.p50, Default::default());
    assert_eq!(result.p90, Default::default());
    assert_eq!(result.p95, Default::default());
    assert_eq!(result.avg, Default::default());
}

#[tokio::test]
async fn run_failure_stats() {
    let server = common::run_mock_http_server().await.unwrap();

    // Successful requests with `Stats::Error`.
    let runner = LoadTestRunner::builder(server.url("/post"), 5, 2)
        .stats(Stats::Error)
        .build()
        .await
        .unwrap();

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    let result = runner
        .run(
            HttpMethod::Post,
            Some(headers),
            Some(Data("{\"message\": \"hello\"}".into())),
            None,
            |_| {},
        )
        .await
        .unwrap();

    assert_eq!(result.success, 5);
    assert_eq!(result.failures, 0);
    assert_eq!(result.completed, 5);
    assert_eq!(result.p50, Default::default());
    assert_eq!(result.p90, Default::default());
    assert_eq!(result.p95, Default::default());
    assert_eq!(result.avg, Default::default());

    // Failed requests with `Stats::Error`.
    let runner = LoadTestRunner::builder(server.url("/post"), 5, 2)
        .stats(Stats::Error)
        .build()
        .await
        .unwrap();

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    let result = runner
        .run(
            HttpMethod::Post,
            Some(headers),
            Some(Data("hello".into())),
            None,
            |_| {},
        )
        .await
        .unwrap();

    assert_eq!(result.success, 0);
    assert_eq!(result.failures, 5);
    assert_eq!(result.completed, 5);
    assert!(result.p50 > Default::default());
    assert!(result.p90 > Default::default());
    assert!(result.p95 > Default::default());
    assert!(result.avg > Default::default());
}

#[tokio::test]
async fn run_all_stats() {
    let server = common::run_mock_http_server().await.unwrap();

    // Successful requests with `Stats::All`.
    let runner = LoadTestRunner::builder(server.url("/post"), 5, 2)
        .stats(Stats::All)
        .build()
        .await
        .unwrap();

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    let result = runner
        .run(
            HttpMethod::Post,
            Some(headers),
            Some(Data("{\"message\": \"hello\"}".into())),
            None,
            |_| {},
        )
        .await
        .unwrap();

    assert_eq!(result.success, 5);
    assert_eq!(result.failures, 0);
    assert_eq!(result.completed, 5);
    assert!(result.p50 > Default::default());
    assert!(result.p90 > Default::default());
    assert!(result.p95 > Default::default());
    assert!(result.avg > Default::default());

    // Failed requests with `Stats::All`.
    let runner = LoadTestRunner::builder(server.url("/post"), 5, 2)
        .stats(Stats::All)
        .build()
        .await
        .unwrap();

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    let result = runner
        .run(
            HttpMethod::Post,
            Some(headers),
            Some(Data("hello".into())),
            None,
            |_| {},
        )
        .await
        .unwrap();

    assert_eq!(result.success, 0);
    assert_eq!(result.failures, 5);
    assert_eq!(result.completed, 5);
    assert!(result.p50 > Default::default());
    assert!(result.p90 > Default::default());
    assert!(result.p95 > Default::default());
    assert!(result.avg > Default::default());
}
