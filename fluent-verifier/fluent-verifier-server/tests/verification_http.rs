mod helpers;

use actix_web::{dev::ServerHandle, web, App, HttpServer};
use fluent_verifier_proto::blockscout::fluent_verifier::v1::ArchiveSource;
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use std::net::TcpListener;

fn verification_request(rpc_endpoint: &str) -> Value {
    json!({
        "git_source": {
            "repository_url": "https://github.com/fluentlabs-xyz/fluentbase.git",
            "commit_ref": "devel"
        },
        "contract_address": "0xe2ea9775f027ed0a69d8dca2dd548cbea0f96704",
        "chain_id": "20994",
        "rpc_endpoint": rpc_endpoint,
        "compile_settings": {
            "sdk_version": "latest",
            "rust_toolchain": "1.92.0",
            "features": [],
            "no_default_features": false,
            "rust_flags": [],
            "manifest_path": "Cargo.toml"
        }
    })
}

fn start_rpc(bytecode: String) -> (String, ServerHandle) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let rpc = HttpServer::new(move || {
        let bytecode = bytecode.clone();
        App::new().route(
            "/",
            web::post().to(move |request: web::Json<Value>| {
                let bytecode = bytecode.clone();
                async move {
                    assert_eq!(request["method"], "eth_getCode");
                    web::Json(json!({ "jsonrpc": "2.0", "id": 1, "result": bytecode }))
                }
            }),
        )
    })
    .workers(1)
    .listen(listener)
    .unwrap()
    .run();
    let handle = rpc.handle();
    tokio::spawn(rpc);
    (endpoint, handle)
}

#[tokio::test]
#[ignore = "Requires a running Docker daemon"]
async fn rejects_invalid_bytecode_without_terminating_the_service() {
    let base = helpers::init_fluent_verifier_server(|settings| settings).await;
    let client = Client::new();

    for bytecode in ["0x", "0xef5201", "0x60006000f3", "0xef5202"] {
        let (rpc_endpoint, handle) = start_rpc(bytecode.to_owned());

        let response = client
            .post(base.join("/api/v1/fluent/verify-wasm").unwrap())
            .json(&verification_request(&rpc_endpoint))
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{bytecode}");
        assert!(response
            .text()
            .await
            .unwrap()
            .contains("not a valid rWasm module"));
        handle.stop(true).await;
    }

    let health: Value = client
        .get(base.join("/health").unwrap())
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(health, json!({ "status": "SERVING" }));
}

#[tokio::test]
#[ignore = "Requires a running Docker daemon"]
async fn rejects_invalid_verification_payloads() {
    let base = helpers::init_fluent_verifier_server(|settings| settings).await;
    let client = Client::new();

    let response = client
        .post(base.join("/api/v1/fluent/verify-wasm").unwrap())
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let mut request = verification_request("http://127.0.0.1:1");
    request["compile_settings"]["rust_toolchain"] = json!(["1.92.0"]);
    let response = client
        .post(base.join("/api/v1/fluent/verify-wasm").unwrap())
        .json(&request)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
#[ignore = "Requires Docker and the ghcr.io/fluentlabs-xyz/fluentbase-build:v1.5.1 image"]
async fn verifies_archive_source_and_reports_a_bytecode_mismatch() {
    let base = helpers::init_fluent_verifier_server(|settings| settings).await;
    let client = Client::new();
    let bytecode = format!(
        "0x{}",
        hex::encode(include_bytes!("fixtures/compiled.rwasm"))
    );
    let (rpc_endpoint, handle) = start_rpc(bytecode);
    let mut request = verification_request(&rpc_endpoint);
    request.as_object_mut().unwrap().remove("git_source");
    request["archive_source"] = serde_json::to_value(ArchiveSource {
        content: bytes::Bytes::from_static(include_bytes!("fixtures/source.tar.gz")),
    })
    .unwrap();
    request["compile_settings"]["sdk_version"] = json!("v1.5.1");
    request["compile_settings"]["rust_toolchain"] = json!("1.93.1");

    let response = client
        .post(base.join("/api/v1/fluent/verify-wasm").unwrap())
        .json(&request)
        .send()
        .await
        .unwrap();
    let status = response.status();
    let result: Value = response.json().await.unwrap();
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], "STATUS_SUCCESS", "{result}");
    assert_eq!(result["result"]["sdk_version"], "v1.5.1");
    assert_eq!(
        result["result"]["rustc_version"],
        "1.93.1-x86_64-unknown-linux-gnu"
    );
    assert_eq!(
        result["result"]["compile_settings"]["rust_toolchain"],
        "1.93.1"
    );
    assert_eq!(
        result["result"]["expected_hash"],
        result["result"]["actual_hash"]
    );
    assert!(result["result"]["source_files"]["src/lib.rs"]
        .as_str()
        .unwrap()
        .contains("fn add"));

    request["compile_settings"]["rust_toolchain"] = json!("");
    let response = client
        .post(base.join("/api/v1/fluent/verify-wasm").unwrap())
        .json(&request)
        .send()
        .await
        .unwrap();
    let status = response.status();
    let result: Value = response.json().await.unwrap();
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], "STATUS_SUCCESS", "{result}");
    assert_eq!(
        result["result"]["rustc_version"],
        "1.93.1-x86_64-unknown-linux-gnu"
    );

    request["compile_settings"]["rust_flags"] = json!(["-Copt-level=0"]);
    let response = client
        .post(base.join("/api/v1/fluent/verify-wasm").unwrap())
        .json(&request)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let result: Value = response.json().await.unwrap();
    assert_eq!(result["status"], "STATUS_BYTECODE_MISMATCH");
    assert!(result["result"].is_null());
    handle.stop(true).await;
}
