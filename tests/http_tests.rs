//! HTTP client behaviour against a mocked server: retries, backoff,
//! rate limiting, error mapping and response parsing. No live GDELT calls.

use gdelt::api::client::{ClientConfig, GdeltClient};
use gdelt::api::doc::{build_search_url, DocSearchParams, DocSearchResponse, DocTimelineResponse};
use gdelt::error::{ExitStatus, GdeltError};
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/api/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

/// Client with tiny backoff so retry tests run fast.
fn fast_client(retries: u32) -> GdeltClient {
    GdeltClient::with_config(ClientConfig {
        timeout: Duration::from_secs(5),
        retries,
        backoff_base: Duration::from_millis(5),
        backoff_max: Duration::from_millis(20),
        ..Default::default()
    })
    .unwrap()
}

async fn request_count(server: &MockServer) -> usize {
    server.received_requests().await.unwrap().len()
}

#[tokio::test]
async fn retries_on_503_then_succeeds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("doc_artlist.json")))
        .mount(&server)
        .await;

    let resp: DocSearchResponse = fast_client(3).get_json(&server.uri()).await.unwrap();
    assert_eq!(resp.articles.len(), 2);
    assert_eq!(request_count(&server).await, 3);
}

#[tokio::test]
async fn gives_up_after_retries_with_retryable_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;

    let err = fast_client(2).get_text(&server.uri()).await.unwrap_err();
    assert!(matches!(
        err,
        GdeltError::Api {
            status_code: Some(502),
            ..
        }
    ));
    assert_eq!(err.exit_status(), ExitStatus::ApiError);
    assert!(err.retryable());
    assert_eq!(request_count(&server).await, 3, "1 attempt + 2 retries");
}

#[tokio::test]
async fn does_not_retry_client_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(400))
        .mount(&server)
        .await;

    let err = fast_client(3).get_text(&server.uri()).await.unwrap_err();
    assert_eq!(err.exit_status(), ExitStatus::ApiError);
    assert!(!err.retryable());
    assert_eq!(request_count(&server).await, 1);
}

#[tokio::test]
async fn http_404_maps_to_not_found() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let err = fast_client(3).get_text(&server.uri()).await.unwrap_err();
    assert_eq!(err.exit_status(), ExitStatus::NotFound);
    assert_eq!(request_count(&server).await, 1);
}

#[tokio::test]
async fn short_retry_after_on_429_is_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"articles\": []}"))
        .mount(&server)
        .await;

    let resp: DocSearchResponse = fast_client(3).get_json(&server.uri()).await.unwrap();
    assert!(resp.articles.is_empty());
    assert_eq!(request_count(&server).await, 2);
}

#[tokio::test]
async fn long_retry_after_on_429_fails_fast_with_rate_limited() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "120"))
        .mount(&server)
        .await;

    let err = fast_client(3).get_text(&server.uri()).await.unwrap_err();
    assert!(matches!(
        err,
        GdeltError::RateLimited {
            retry_after_secs: 120
        }
    ));
    assert_eq!(err.exit_status(), ExitStatus::RateLimited);
    assert_eq!(request_count(&server).await, 1);

    let json = err.to_json();
    assert_eq!(json["error"]["code"], "RATE_LIMITED");
    assert_eq!(json["error"]["exit_code"], 12);
    assert_eq!(json["error"]["retry_after_secs"], 120);
    assert_eq!(json["error"]["retryable"], true);
}

#[tokio::test]
async fn gdelt_plain_text_rate_limit_body_is_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            "Please limit requests to one every 5 seconds or contact us for larger queries.",
        ))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("doc_artlist.json")))
        .mount(&server)
        .await;

    // The 5-second GDELT interval is within the automatic-wait threshold.
    let started = std::time::Instant::now();
    let resp: DocSearchResponse = fast_client(1).get_json(&server.uri()).await.unwrap();
    assert_eq!(resp.articles.len(), 2);
    assert!(started.elapsed() >= Duration::from_secs(5));
}

#[tokio::test]
async fn gdelt_plain_text_rate_limit_without_retries_is_rate_limited() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("Please limit requests to one every 5 seconds."),
        )
        .mount(&server)
        .await;

    let err = fast_client(0).get_text(&server.uri()).await.unwrap_err();
    assert_eq!(err.exit_status(), ExitStatus::RateLimited);
}

#[tokio::test]
async fn plain_text_api_error_is_reported_not_parsed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("Your search contained a phrase that was too short."),
        )
        .mount(&server)
        .await;

    let err = fast_client(0)
        .get_json::<DocSearchResponse>(&server.uri())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("phrase that was too short"));
    assert_eq!(err.exit_status(), ExitStatus::ApiError);
}

#[tokio::test]
async fn long_multibyte_error_text_does_not_panic() {
    let server = MockServer::start().await;
    // 300 multi-byte characters: byte-slicing at 200 would split a char.
    let body = "é".repeat(300);
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let err = fast_client(0)
        .get_json::<DocSearchResponse>(&server.uri())
        .await
        .unwrap_err();
    assert!(err.to_string().ends_with("..."));
}

#[tokio::test]
async fn download_can_outlast_the_api_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(450))
                .set_body_bytes(b"file".to_vec()),
        )
        .mount(&server)
        .await;

    let client = GdeltClient::with_config(ClientConfig {
        timeout: Duration::from_millis(150),
        retries: 0,
        ..Default::default()
    })
    .unwrap();
    let err = client.get_text(&server.uri()).await.unwrap_err();
    assert_eq!(err.exit_status(), ExitStatus::Timeout);
    assert_eq!(client.download_file(&server.uri()).await.unwrap(), "file");
    assert_eq!(request_count(&server).await, 2);
}

#[tokio::test]
async fn download_retries_a_stalled_body_but_keeps_reading_while_progressing() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::{sleep, timeout};

    async fn begin_response(listener: &TcpListener) -> TcpStream {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut lines = BufReader::new(&mut stream).lines();
        while let Some(line) = lines.next_line().await.unwrap() {
            if line.is_empty() {
                break;
            }
        }
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        stream
    }

    // Keep the partial response open until the client times out and retries.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/file", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut stalled = begin_response(&listener).await;
        stalled.write_all(b"x").await.unwrap();
        let mut retry = begin_response(&listener).await;
        // The whole body takes longer than the idle timeout, but each gap is shorter.
        for byte in b"file" {
            sleep(Duration::from_millis(175)).await;
            retry.write_all(&[*byte]).await.unwrap();
        }
    });

    let client = GdeltClient::with_config(ClientConfig {
        timeout: Duration::from_millis(100),
        download_idle_timeout: Duration::from_millis(500),
        retries: 1,
        backoff_base: Duration::from_millis(5),
        ..Default::default()
    })
    .unwrap();
    let body = timeout(Duration::from_secs(5), client.download_file(&url))
        .await
        .expect("stalled download was never retried")
        .unwrap();
    assert_eq!(body, "file");
    server.await.unwrap();
}

#[tokio::test]
async fn timeout_maps_to_timeout_exit_code() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(2)))
        .mount(&server)
        .await;

    let client = GdeltClient::with_config(ClientConfig {
        timeout: Duration::from_millis(200),
        retries: 1,
        backoff_base: Duration::from_millis(5),
        backoff_max: Duration::from_millis(10),
        ..Default::default()
    })
    .unwrap();
    let err = client.get_text(&server.uri()).await.unwrap_err();
    assert_eq!(err.exit_status(), ExitStatus::Timeout);
    assert!(err.retryable());
    assert_eq!(request_count(&server).await, 2, "timeouts are retried");
}

#[tokio::test]
async fn connection_refused_maps_to_network_error() {
    // Bind then drop a listener to get a port with nothing behind it.
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let err = fast_client(1)
        .get_text(&format!("http://127.0.0.1:{}/", port))
        .await
        .unwrap_err();
    assert_eq!(err.exit_status(), ExitStatus::NetworkError);
    assert_eq!(err.to_json()["error"]["code"], "NETWORK_ERROR");
}

#[tokio::test]
async fn timeline_series_shape_is_flattened() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/timeline"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("doc_timeline_vol.json")))
        .mount(&server)
        .await;

    let resp: DocTimelineResponse = fast_client(0)
        .get_json(&format!("{}/timeline", server.uri()))
        .await
        .unwrap();
    assert_eq!(resp.timeline.len(), 3);
    assert_eq!(resp.timeline[0].date, "20241201T000000Z");
    assert_eq!(resp.timeline[0].series.as_deref(), Some("Volume Intensity"));
    assert!((resp.timeline[2].value - 0.5012).abs() < 1e-9);
}

#[test]
fn timeline_flat_shape_still_accepted() {
    let resp: DocTimelineResponse =
        serde_json::from_str(r#"{"timeline":[{"date":"20241201T000000Z","value":1.5}]}"#).unwrap();
    assert_eq!(resp.timeline.len(), 1);
    assert_eq!(resp.timeline[0].series, None);
}

#[test]
fn empty_response_body_is_empty_result() {
    let resp: DocSearchResponse = serde_json::from_str("{}").unwrap();
    assert!(resp.articles.is_empty());
}

#[test]
fn doc_search_filters_become_query_operators() {
    let url = build_search_url(&DocSearchParams {
        query: "climate".into(),
        timespan: Some("24h".into()),
        source_lang: Some("spanish".into()),
        source_country: Some("united states".into()),
        domain: Some("bbc.co.uk".into()),
        theme: Some("ENV_CLIMATECHANGE".into()),
        tone_min: Some(-5.0),
        tone_max: Some(5.0),
        max_records: Some(1000),
        sort: Some("datedesc".into()),
        ..Default::default()
    });
    let parsed = url::Url::parse(&url).unwrap();
    let q: std::collections::HashMap<_, _> = parsed.query_pairs().into_owned().collect();
    assert_eq!(
        q["query"],
        "climate sourcelang:spanish sourcecountry:\"united states\" domain:bbc.co.uk theme:ENV_CLIMATECHANGE tone>-5 tone<5"
    );
    assert_eq!(q["timespan"], "24h");
    assert_eq!(q["maxrecords"], "250", "GDELT caps ArtList at 250");
    for bogus in [
        "sourcelang",
        "sourcecountry",
        "domain",
        "theme",
        "tonemin",
        "tonemax",
    ] {
        assert!(
            !q.contains_key(bogus),
            "{bogus} is not a DOC 2.0 URL parameter"
        );
    }
}

#[test]
fn doc_search_explicit_range_overrides_timespan() {
    let url = build_search_url(&DocSearchParams {
        query: "election".into(),
        timespan: Some("24h".into()),
        start_datetime: Some("20240101000000".into()),
        end_datetime: Some("20240102000000".into()),
        ..Default::default()
    });
    let parsed = url::Url::parse(&url).unwrap();
    let q: std::collections::HashMap<_, _> = parsed.query_pairs().into_owned().collect();
    assert!(!q.contains_key("timespan"));
    assert_eq!(q["startdatetime"], "20240101000000");
    assert_eq!(q["enddatetime"], "20240102000000");
}
