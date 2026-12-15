//! Exercise the real SDK serializer and version checks without AWS credentials.
use super::*;
use serde_json::{json, Value};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    task::JoinHandle,
};

const PATH: &str = "/app/key";

async fn fixture(responses: Vec<Value>) -> (Provider, JoinHandle<Vec<(String, Value)>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut calls = Vec::new();
        for reply in responses {
            let (stream, _) = timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            let mut io = BufReader::new(stream);
            let mut size = 0;
            let mut op = String::new();
            loop {
                let mut line = String::new();
                assert!(io.read_line(&mut line).await.unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some((k, v)) = line.trim().split_once(':') {
                    if k.eq_ignore_ascii_case("content-length") {
                        size = v.trim().parse().unwrap();
                    }
                    if k.eq_ignore_ascii_case("x-amz-target") {
                        op = v.trim().rsplit('.').next().unwrap().into();
                    }
                }
            }
            assert!(size > 0 && size < 16384);
            let mut body = vec![0; size];
            io.read_exact(&mut body).await.unwrap();
            calls.push((op, serde_json::from_slice(&body).unwrap()));
            let body = reply.to_string();
            let wire = format!("HTTP/1.1 200 OK\r\nContent-Type: application/x-amz-json-1.1\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
            io.get_mut().write_all(wire.as_bytes()).await.unwrap();
        }
        calls
    });
    let config = aws_sdk_ssm::Config::builder()
        .behavior_version_latest()
        .endpoint_url(endpoint)
        .region(Region::new("us-east-1"))
        .credentials_provider(aws_credential_types::Credentials::new(
            "test", "test", None, None, "fixture",
        ))
        .retry_config(aws_config::retry::RetryConfig::standard().with_max_attempts(1))
        .build();
    let ws = Workspace {
        workspace: "test".into(),
        profile: "test".into(),
        account: "111122223333".into(),
        region: "us-east-1".into(),
        prefix: "/app/".into(),
        demo: false,
        local: false,
        kms_key_id: None,
    };
    (
        Provider {
            ws,
            backend: Backend::Aws(Client::from_conf(config)),
        },
        server,
    )
}

fn response(version: i64) -> Value {
    json!({"Parameter":{"Name":PATH,"Value":"artificial","Type":"SecureString","Version":version,
        "ARN":"arn:aws:ssm:us-east-1:111122223333:parameter/app/key"}})
}

fn metadata() -> Value {
    json!({"Parameters":[{"Name":PATH,"Version":3,"Type":"SecureString","Tier":"Advanced","KeyId":"alias/custom"}]})
}

#[tokio::test]
async fn kms_requirement_pins_new_writes_and_rejects_a_conflicting_rotation() {
    const KEY: &str = "arn:aws:kms:us-east-1:111122223333:key/12341234-abcd-1234-1234-123412341234";
    assert!(validate_kms(KEY, "us-east-1", "111122223333").is_ok());
    assert!(validate_kms(KEY, "us-west-2", "111122223333").is_err());
    assert!(validate_kms(KEY, "us-east-1", "444455556666").is_err());
    assert!(validate_kms("alias/aws/ssm", "us-east-1", "111122223333").is_err());
    let (mut provider, calls) = fixture(vec![json!({"Version":1}), response(1), metadata()]).await;
    provider.ws.kms_key_id = Some(KEY.into());
    assert_eq!(provider.put(PATH, "artificial", 0).await.unwrap(), 1);
    assert!(provider.put(PATH, "artificial", 3).await.is_err());
    let calls = calls.await.unwrap();
    assert_eq!(calls[0].1["KeyId"], KEY);
    assert_eq!(calls[2].0, "DescribeParameters");
}

#[tokio::test]
async fn create_never_overwrites_and_verifies_exact_version() {
    let (provider, calls) = fixture(vec![json!({"Version":1}), response(1)]).await;
    assert_eq!(provider.put(PATH, "artificial", 0).await.unwrap(), 1);
    let calls = calls.await.unwrap();
    assert_eq!(calls[0].0, "PutParameter");
    let put = &calls[0].1;
    assert_eq!(put["Type"], "SecureString");
    assert_eq!(put["Tier"], "Standard");
    assert_eq!(put["KeyId"], "alias/aws/ssm");
    assert_eq!(put["Name"], PATH);
    assert_eq!(put["Value"], "artificial");
    assert_eq!(put["Overwrite"], false);
    assert_eq!(
        calls[1],
        (
            "GetParameter".into(),
            json!({"Name":"/app/key:1","WithDecryption":true})
        )
    );
}

#[tokio::test]
async fn rotate_preserves_original_key_and_tier() {
    let (provider, calls) = fixture(vec![metadata(), json!({"Version":4}), response(4)]).await;
    assert_eq!(provider.put(PATH, "artificial", 3).await.unwrap(), 4);
    let calls = calls.await.unwrap();
    assert_eq!(calls[0].0, "DescribeParameters");
    assert_eq!(calls[1].1["Overwrite"], true);
    assert_eq!(calls[1].1["KeyId"], "alias/custom");
    assert_eq!(calls[1].1["Tier"], "Advanced");
    assert_eq!(calls[2].1["Name"], "/app/key:4");
}

#[tokio::test]
async fn stale_rotation_stops_before_writing() {
    let (provider, calls) = fixture(vec![metadata()]).await;
    let error = provider.put(PATH, "artificial", 2).await.unwrap_err();
    assert_eq!(error.to_string(), STALE);
    assert_eq!(calls.await.unwrap()[0].0, "DescribeParameters");
}

#[tokio::test]
async fn wrong_account_or_version_rejects_returned_value() {
    let mut wrong = response(1);
    wrong["Parameter"]["ARN"] = json!("arn:aws:ssm:us-east-1:444455556666:parameter/app/key");
    let (provider, calls) = fixture(vec![wrong, response(2)]).await;
    for _ in 0..2 {
        let error = provider.read(PATH, Some(1)).await.unwrap_err();
        assert!(!error.to_string().contains("artificial"));
    }
    assert_eq!(calls.await.unwrap().len(), 2);
}
