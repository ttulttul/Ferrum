use crate::{auth_service::AuthService, router, voice::INCLUDE_V0115_VOICE_FIELDS, AppState};
use axum::{
    body::{to_bytes, Body},
    http::{header, Method, Request, StatusCode},
    routing::{get, post},
    Json, Router,
};
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
};
use tempfile::tempdir;
use tower::ServiceExt;

const TEST_BOOTSTRAP: &str = "voice-test-owner-secret";

async fn test_state(dir: &Path) -> Arc<AppState> {
    AppState::with_auth(dir, vec![], AuthService::with_bootstrap(TEST_BOOTSTRAP))
        .await
        .unwrap()
}

async fn mint_token(state: &AppState, scopes: &[&str]) -> String {
    let (_, owner_token) = state
        .auth
        .browser_session(TEST_BOOTSTRAP, None)
        .expect("owner browser session");
    let owner = state.auth.principal(&owner_token).expect("owner principal");
    let pairing = state
        .auth
        .pair(&owner, &json!({ "label": "voice-test", "scopes": scopes }))
        .expect("pair");
    let code = pairing["credential"].as_str().expect("credential");
    let exchanged = state.auth.exchange(code, None).expect("exchange");
    exchanged["access_token"]
        .as_str()
        .expect("access_token")
        .to_owned()
}

async fn send_req(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = if let Some(json_body) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json_body.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap()
        .to_vec();
    (status, headers, bytes)
}

fn mp3_frame(marker: u8) -> Vec<u8> {
    // Valid MPEG-1 Layer III 64 kbps 44.1 kHz frame (208 bytes, 1152/44100 s).
    let mut frame = vec![0u8; 208];
    frame[0] = 0xff;
    frame[1] = 0xfb;
    frame[2] = 0x50;
    frame[3] = marker;
    frame
}

#[tokio::test]
async fn phase1_ci_compatibility_gates_v0115_fields() {
    const { assert!(!INCLUDE_V0115_VOICE_FIELDS) };
    let dir = tempdir().unwrap();
    let state = test_state(dir.path()).await;
    let app = router(state.clone());
    let token = mint_token(&state, &["orchestration:operate", "settings:write"]).await;

    // Store an ElevenLabs key and verify it persists, while GET /api/voice/cloud/keys
    // still omits "elevenlabs" when INCLUDE_V0115_VOICE_FIELDS is false.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&token),
        Some(json!({ "key": "el-secret-key" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(state.voice.elevenlabs_configured().unwrap());

    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/cloud/keys",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let keys: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(keys, json!({"openai":false,"xai":false,"openrouter":false}));
    assert!(keys.get("elevenlabs").is_none());

    // GET /api/voice/status must omit modelLoadState while INCLUDE_V0115_VOICE_FIELDS is false.
    let (status, _, body) =
        send_req(&app, Method::GET, "/api/voice/status", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let st: Value = serde_json::from_slice(&body).unwrap();
    assert!(st.get("modelLoadState").is_none());
}

#[tokio::test]
async fn elevenlabs_key_storage_persists_clears_and_enforces_scopes() {
    let dir = tempdir().unwrap();
    let state = test_state(dir.path()).await;
    let app = router(state.clone());
    let operate_only = mint_token(&state, &["orchestration:operate"]).await;
    let settings_only = mint_token(&state, &["settings:write"]).await;
    let with_providers = mint_token(&state, &["settings:write", "providers:manage"]).await;

    // Without settings:write -> 403.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&operate_only),
        Some(json!({ "key": "el-key" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Invalid URI-like key string -> 400.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&settings_only),
        Some(json!({ "key": "op://Work/Voice/key" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // SecretReference without providers:manage -> 403 naming providers:manage.
    let reference = json!({ "provider": "work", "reference": "op://Work/Voice/key" });
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&settings_only),
        Some(json!({ "key": reference })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let err: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(err["requiredPermission"], "providers:manage");

    // SecretReference with providers:manage -> 204 and persists across restart.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&with_providers),
        Some(json!({ "key": reference })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let restarted = AppState::new(dir.path(), vec![]).await.unwrap();
    assert!(restarted.voice.elevenlabs_configured().unwrap());

    // Literal key overwrites ref and persists across restart.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&settings_only),
        Some(json!({ "key": "  el-literal-123  " })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let restarted = AppState::new(dir.path(), vec![]).await.unwrap();
    assert_eq!(
        restarted.settings.get_speech_key("elevenlabs").unwrap(),
        json!("el-literal-123")
    );

    // Clearing with null removes it across restart.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&settings_only),
        Some(json!({ "key": null })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let restarted = AppState::new(dir.path(), vec![]).await.unwrap();
    assert!(!restarted.voice.elevenlabs_configured().unwrap());
}

#[tokio::test]
async fn unload_model_enforces_scope_and_validation() {
    let dir = tempdir().unwrap();
    let state = test_state(dir.path()).await;
    let app = router(state.clone());
    let operate_only = mint_token(&state, &["orchestration:operate"]).await;
    let settings_only = mint_token(&state, &["settings:write"]).await;

    // Anonymous -> 401.
    let (status, _, _) = send_req(&app, Method::POST, "/api/voice/models/unload", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Operate only -> 403.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/models/unload",
        Some(&operate_only),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let err: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(err["requiredPermission"], "settings:write");

    // Non-empty body -> 400.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/models/unload",
        Some(&settings_only),
        Some(json!({ "extra": true })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let err: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(err["code"], "invalid_request");
    assert_eq!(err["reason"], "invalid_command");

    // Valid empty POST -> 204.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/models/unload",
        Some(&settings_only),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());
}

#[tokio::test]
async fn openrouter_oauth_pkce_callback_and_code_flows() {
    let dir = tempdir().unwrap();
    let state = test_state(dir.path()).await;

    // Start local mock OpenRouter token exchange server.
    let exchange_calls = Arc::new(AtomicUsize::new(0));
    let last_body: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
    let calls_ref = exchange_calls.clone();
    let body_ref = last_body.clone();
    let mock_router = Router::new().route(
        "/api/v1/auth/keys",
        post(move |Json(payload): Json<Value>| {
            let calls_ref = calls_ref.clone();
            let body_ref = body_ref.clone();
            async move {
                calls_ref.fetch_add(1, Ordering::SeqCst);
                *body_ref.lock().unwrap() = Some(payload.clone());
                match payload["code"].as_str() {
                    Some("good-code") => {
                        (StatusCode::OK, Json(json!({ "key": "sk-or-v1-signed" })))
                    }
                    Some("bad-code") => (
                        StatusCode::FORBIDDEN,
                        Json(json!({ "error": "invalid code" })),
                    ),
                    _ => (
                        StatusCode::BAD_GATEWAY,
                        Json(json!({ "error": "upstream down" })),
                    ),
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let mock_server =
        tokio::spawn(async move { axum::serve(listener, mock_router).await.unwrap() });
    let mock_base = format!("http://{mock_addr}");
    state
        .voice
        .set_cloud_endpoints(&mock_base, &mock_base, &mock_base);

    let app = router(state.clone());
    let operate_only = mint_token(&state, &["orchestration:operate"]).await;
    let settings = mint_token(&state, &["settings:write", "orchestration:operate"]).await;

    // Scope enforcement on sign-in endpoints.
    for path in [
        "/api/voice/cloud/openrouter/sign-in",
        "/api/voice/cloud/openrouter/sign-in/code",
        "/api/voice/cloud/openrouter/sign-in/status",
    ] {
        let (status, _, _) = send_req(
            &app,
            Method::POST,
            path,
            Some(&operate_only),
            Some(json!({})),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "{path} must require settings:write"
        );
    }

    // Callback URL validation rejects unsafe URLs.
    for bad_url in [
        "http://example.com/api/voice/cloud/openrouter/callback",
        "http://127.0.0.1:7243/api/voice/cloud/openrouter/callback",
        "https://user:pass@example.com/api/voice/cloud/openrouter/callback",
        "https://example.com/other/path",
        "not-a-url",
    ] {
        let (status, _, _) = send_req(
            &app,
            Method::POST,
            "/api/voice/cloud/openrouter/sign-in",
            Some(&settings),
            Some(json!({ "callbackUrl": bad_url })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "must reject {bad_url}");
    }

    // 1. Callback flow (localhost HTTP callback allowed).
    let cb = "http://localhost:7243/api/voice/cloud/openrouter/callback";
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in",
        Some(&settings),
        Some(json!({ "callbackUrl": cb })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let started: Value = serde_json::from_slice(&body).unwrap();
    let auth_url = url::Url::parse(started["authorizationUrl"].as_str().unwrap()).unwrap();
    let sign_in_state = started["state"].as_str().unwrap().to_owned();
    let query: std::collections::HashMap<_, _> = auth_url.query_pairs().into_owned().collect();
    assert_eq!(query.get("callback_url").map(String::as_str), Some(cb));
    assert_eq!(
        query.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    assert_eq!(
        query.get("state").map(String::as_str),
        Some(sign_in_state.as_str())
    );
    assert!(query.get("key_label").unwrap().starts_with("T3 Code ("));
    let challenge = query.get("code_challenge").unwrap().clone();

    // Status is pending.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/status",
        Some(&settings),
        Some(json!({ "state": sign_in_state })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "status": "pending" })
    );

    // Public unauthenticated GET callback completes sign-in!
    let (status, headers, body) = send_req(
        &app,
        Method::GET,
        &format!("/api/voice/cloud/openrouter/callback?state={sign_in_state}&code=good-code"),
        None, // NO auth header!
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    assert_eq!(headers.get("referrer-policy").unwrap(), "no-referrer");
    assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
    assert!(headers
        .get("content-security-policy")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("frame-ancestors 'none'"));
    let html = String::from_utf8(body).unwrap();
    assert!(html.contains("Signed in to OpenRouter"));

    // Verify PKCE verifier matches S256 challenge and key was saved.
    let exchanged = last_body.lock().unwrap().clone().unwrap();
    let verifier = exchanged["code_verifier"].as_str().unwrap();
    assert_eq!(
        URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())),
        challenge
    );
    assert_eq!(state.voice.cloud_keys().await.unwrap()["openrouter"], true);

    // Status is signed-in.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/status",
        Some(&settings),
        Some(json!({ "state": sign_in_state })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "status": "signed-in" })
    );

    // Replaying the same state is rejected (400 HTML), does NOT hit upstream again,
    // and does NOT overwrite the signed-in status!
    let (status, _, body) = send_req(
        &app,
        Method::GET,
        &format!("/api/voice/cloud/openrouter/callback?state={sign_in_state}&code=good-code"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8(body).unwrap().contains("expired"));
    assert_eq!(exchange_calls.load(Ordering::SeqCst), 1);

    let (_, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/status",
        Some(&settings),
        Some(json!({ "state": sign_in_state })),
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "status": "signed-in" })
    );

    // Callback without state/code -> 400 HTML.
    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/cloud/openrouter/callback",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8(body)
        .unwrap()
        .contains("OpenRouter sign-in didn’t finish"));

    // 2. Pasted-code flow (callbackUrl: null) with rejected code -> 422.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in",
        Some(&settings),
        Some(json!({ "callbackUrl": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let pasted: Value = serde_json::from_slice(&body).unwrap();
    let pasted_url = url::Url::parse(pasted["authorizationUrl"].as_str().unwrap()).unwrap();
    assert!(!pasted_url.query_pairs().any(|(k, _)| k == "callback_url"));
    let pasted_state = pasted["state"].as_str().unwrap();

    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/code",
        Some(&settings),
        Some(json!({ "state": pasted_state, "code": "bad-code" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "_tag": "OpenRouterSignInError", "reason": "rejected" })
    );

    let (_, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/status",
        Some(&settings),
        Some(json!({ "state": pasted_state })),
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "status": "rejected" })
    );

    // Unknown state status -> expired; finish unknown state -> 422 expired.
    let (_, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/status",
        Some(&settings),
        Some(json!({ "state": "never-started" })),
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "status": "expired" })
    );
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/openrouter/sign-in/code",
        Some(&settings),
        Some(json!({ "state": "never-started", "code": "abc" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "_tag": "OpenRouterSignInError", "reason": "expired" })
    );

    mock_server.abort();
}

#[tokio::test]
async fn local_synthesis_catalog_lifecycle_scopes_and_host_path_stripping() {
    let dir = tempdir().unwrap();
    let state = test_state(dir.path()).await;
    let app = router(state.clone());

    let operate = mint_token(&state, &["orchestration:operate"]).await;
    let settings = mint_token(&state, &["settings:write"]).await;
    let settings_and_fs = mint_token(&state, &["settings:write", "filesystem:read"]).await;
    let all_scopes = mint_token(
        &state,
        &["orchestration:operate", "settings:write", "filesystem:read"],
    )
    .await;

    // GET local models needs orchestration:operate.
    let (status, _, _) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/local/models",
        Some(&settings),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/local/models",
        Some(&operate),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let catalog: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(catalog["defaultModel"], "kokoro-82m");
    assert_eq!(catalog["apiKeyProvider"], Value::Null);
    assert_eq!(catalog["wordTimingModel"]["state"], "downloadable");
    assert!(catalog["models"].as_array().unwrap().len() >= 10);

    // POST prepare needs orchestration:operate and returns 204.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/prepare",
        Some(&settings),
        Some(json!({ "model": "" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/prepare",
        Some(&operate),
        Some(json!({ "model": "" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // POST download needs settings:write, installs model and word-timing, rejects unknown.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/download",
        Some(&operate),
        Some(json!({ "modelId": "supertonic-3" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/download",
        Some(&settings),
        Some(json!({ "modelId": "does-not-exist" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/download",
        Some(&settings),
        Some(json!({ "modelId": "word-timing" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["wordTimingModel"]["state"],
        "installed"
    );

    // Cancel returns catalog cleanly.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/cancel",
        Some(&settings),
        Some(json!({ "modelId": "supertonic-3" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Link requires BOTH settings:write AND filesystem:read.
    let model_dir = dir.path().join("linked-models");
    std::fs::create_dir_all(&model_dir).unwrap();
    let model_file = model_dir.join("kokoro-82m-q8_0.gguf");
    std::fs::write(&model_file, b"gguf").unwrap();

    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/link",
        Some(&settings),
        Some(json!({ "path": model_dir.to_str().unwrap() })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["requiredPermission"],
        "filesystem:read"
    );

    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/link",
        Some(&settings_and_fs),
        Some(json!({ "path": model_dir.to_str().unwrap() })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let linked_catalog: Value = serde_json::from_slice(&body).unwrap();
    let kokoro = linked_catalog["models"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "kokoro-82m")
        .unwrap();
    assert_eq!(kokoro["install"]["state"], "installed");
    assert_eq!(
        kokoro["install"]["linkedFrom"],
        model_file.to_str().unwrap()
    );

    // Caller WITHOUT filesystem:read does NOT see linkedFrom!
    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/local/models",
        Some(&operate),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!String::from_utf8(body).unwrap().contains("linked-models"));

    // Caller WITH filesystem:read DOES see linkedFrom.
    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/local/models",
        Some(&all_scopes),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(String::from_utf8(body).unwrap().contains("linked-models"));

    // Remove uninstalls kokoro-82m.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/local/models/remove",
        Some(&settings),
        Some(json!({ "modelId": "kokoro-82m" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let after_remove: Value = serde_json::from_slice(&body).unwrap();
    let kokoro = after_remove["models"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "kokoro-82m")
        .unwrap();
    assert_eq!(kokoro["install"]["state"], "downloadable");
}

#[tokio::test]
async fn cloud_synthesis_catalog_stream_timings_audio_and_math() {
    let dir = tempdir().unwrap();
    let state = test_state(dir.path()).await;

    // Local mock server simulating ElevenLabs, xAI, and OpenRouter synthesis APIs.
    type RecordedHeaders = Arc<Mutex<Vec<(String, Option<String>, Option<String>)>>>;
    let seen_headers: RecordedHeaders = Arc::new(Mutex::new(Vec::new()));
    let hdrs_models = seen_headers.clone();
    let hdrs_tts = seen_headers.clone();
    let mock_router = Router::new()
        .route(
            "/v1/models",
            get(move |headers: axum::http::HeaderMap| {
                let hdrs = hdrs_models.clone();
                async move {
                    hdrs.lock().unwrap().push((
                        "/v1/models".into(),
                        headers
                            .get("xi-api-key")
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_owned),
                        headers
                            .get(header::AUTHORIZATION)
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_owned),
                    ));
                    Json(json!([
                        { "model_id": "eleven_multilingual_v2", "name": "Multilingual v2", "can_do_text_to_speech": true },
                        { "model_id": "eleven_sts", "name": "STS", "can_do_text_to_speech": false }
                    ]))
                }
            }),
        )
        .route(
            "/v2/voices",
            get(|| async {
                Json(json!({ "voices": [{ "voice_id": "voice-123", "name": "Rachel" }] }))
            }),
        )
        .route(
            "/v1/text-to-speech/:voice/stream/with-timestamps",
            post(move |headers: axum::http::HeaderMap, Json(payload): Json<Value>| {
                let hdrs = hdrs_tts.clone();
                async move {
                    hdrs.lock().unwrap().push((
                        "elevenlabs-tts".into(),
                        headers
                            .get("xi-api-key")
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_owned),
                        headers
                            .get(header::AUTHORIZATION)
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_owned),
                    ));
                    let text = payload["text"].as_str().unwrap_or("");
                    if text == "TRIGGER_RATE_LIMIT" {
                        return (StatusCode::TOO_MANY_REQUESTS, "rate limited").into_response();
                    }
                    let chars: Vec<String> = text.chars().map(|c| c.to_string()).collect();
                    let starts: Vec<f64> = (0..chars.len()).map(|i| i as f64 * 0.01).collect();
                    let ends: Vec<f64> = (0..chars.len()).map(|i| (i + 1) as f64 * 0.01).collect();
                    let mut audio = Vec::new();
                    audio.extend(mp3_frame(0));
                    audio.extend(mp3_frame(1));
                    audio.extend(mp3_frame(2));
                    let line1 = json!({
                        "audio_base64": null,
                        "alignment": {
                            "characters": chars,
                            "character_start_times_seconds": starts,
                            "character_end_times_seconds": ends,
                        }
                    });
                    let line2 = json!({
                        "audio_base64": STANDARD.encode(&audio),
                        "alignment": null,
                    });
                    (StatusCode::OK, format!("{line1}\n{line2}\n")).into_response()
                }
            }),
        )
        .route(
            "/api/v1/models",
            get(|| async {
                Json(json!({
                    "data": [
                        { "id": "google/gemini-tts", "name": "Gemini TTS", "supported_voices": ["reader"] },
                        { "id": "qwen/qwen-audio-3.0-tts-flash", "name": "Qwen TTS", "supported_voices": ["Cherry"] }
                    ]
                }))
            }),
        )
        .route(
            "/v1/tts/voices",
            get(|| async { Json(json!({ "voices": [{ "voice_id": "eve" }] })) }),
        )
        .route(
            "/v1/tts",
            post(|| async {
                let mut audio = Vec::new();
                audio.extend(mp3_frame(10));
                audio.extend(mp3_frame(11));
                ([(header::CONTENT_TYPE, "audio/mpeg")], audio)
            }),
        );
    use axum::response::IntoResponse;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let mock_server =
        tokio::spawn(async move { axum::serve(listener, mock_router).await.unwrap() });
    let mock_base = format!("http://{mock_addr}");
    state
        .voice
        .set_cloud_endpoints(&mock_base, &mock_base, &mock_base);

    let app = router(state.clone());
    let token = mint_token(&state, &["orchestration:operate", "settings:write"]).await;

    // Invalid synthesis provider -> 400.
    let (status, _, _) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/openai/models",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Missing key on xAI: GET models returns 200 with error string; POST stream returns 422.
    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/xai/models",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let xai_err_cat: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(xai_err_cat["models"], json!([]));
    assert!(xai_err_cat["error"].as_str().unwrap().contains("Add your"));
    assert!(xai_err_cat.get("wordTimingModel").is_some());

    let req_body = json!({
        "text": "Hello world.",
        "model": "",
        "voice": "",
        "speed": 1.0,
        "language": "en"
    });
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/xai/stream",
        Some(&token),
        Some(req_body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let err: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        err,
        json!({ "_tag": "SpeechSynthesisError", "provider": "xai", "reason": "missing-key" })
    );
    assert!(err.get("cause").is_none());

    // Oversized text -> 400.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/xai/stream",
        Some(&token),
        Some(json!({
            "text": "a".repeat(32_001),
            "model": "",
            "voice": "",
            "speed": 1.0,
            "language": "en"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // OpenRouter synthesis catalog (public, chooses qwen default, includes wordTimingModel).
    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/openrouter/models",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let or_cat: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(or_cat["defaultModel"], "qwen/qwen-audio-3.0-tts-flash");
    assert_eq!(or_cat["models"].as_array().unwrap().len(), 2);
    assert!(or_cat.get("wordTimingModel").is_some());

    // Save ElevenLabs key, fetch catalog, verify xi-api-key only (no Authorization),
    // wordTimings = "provider", and NO wordTimingModel.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/cloud/elevenlabs/key",
        Some(&token),
        Some(json!({ "key": "el-api-key" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, body) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/elevenlabs/models",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let el_cat: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(el_cat["wordTimings"], "provider");
    assert!(el_cat.get("wordTimingModel").is_none());
    assert_eq!(el_cat["models"].as_array().unwrap().len(), 1);
    assert_eq!(el_cat["models"][0]["id"], "eleven_multilingual_v2");
    assert_eq!(el_cat["models"][0]["voiceNames"]["voice-123"], "Rachel");

    // Start ElevenLabs synthesis stream -> returns token, timings have words & duration,
    // public audio route serves MP3 and supports `at` seeking!
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/elevenlabs/stream",
        Some(&token),
        Some(req_body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let stream_token = serde_json::from_slice::<Value>(&body).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();

    // Check ElevenLabs sent xi-api-key and never Authorization.
    for (_, xi_key, auth) in seen_headers.lock().unwrap().iter() {
        assert_eq!(xi_key.as_deref(), Some("el-api-key"));
        assert!(auth.is_none());
    }

    // Read audio via public /api/voice/synthesis/audio (no auth header needed!).
    let (status, headers, audio_bytes) = send_req(
        &app,
        Method::GET,
        &format!("/api/voice/synthesis/audio?token={stream_token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "audio/mpeg");
    assert_eq!(
        headers.get(header::CACHE_CONTROL).unwrap(),
        "no-store, no-transform"
    );
    assert_eq!(audio_bytes.len(), 208 * 3);

    // Seek with `at` into second frame.
    let frame_s = 1152.0 / 44100.0;
    let (status, _, sought) = send_req(
        &app,
        Method::GET,
        &format!(
            "/api/voice/synthesis/audio?token={stream_token}&at={}",
            frame_s * 1.5
        ),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sought.len(), 208 * 2);
    assert_eq!(sought[3], 1);

    // Unknown audio token -> 404.
    let (status, _, _) = send_req(
        &app,
        Method::GET,
        "/api/voice/synthesis/audio?token=unknown",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Poll timings -> words + done + durationSeconds.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/timings",
        Some(&token),
        Some(json!({ "token": stream_token, "after": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let timings: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(timings["done"], true);
    let words = timings["words"].as_array().unwrap();
    assert_eq!(words.len(), 2);
    assert_eq!(words[0]["start"], 0);
    assert_eq!(words[0]["end"], 5);
    assert_eq!(words[1]["start"], 6);
    assert_eq!(words[1]["end"], 12);
    assert!((timings["durationSeconds"].as_f64().unwrap() - 3.0 * frame_s).abs() < 1e-6);

    // Unknown timings token -> finished immediately with empty words.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/timings",
        Some(&token),
        Some(json!({ "token": "missing-token", "after": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "words": [], "done": true })
    );

    // Upstream 429 maps to 422 rate-limit without leaking body.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/elevenlabs/stream",
        Some(&token),
        Some(json!({
            "text": "TRIGGER_RATE_LIMIT",
            "model": "",
            "voice": "",
            "speed": 1.0,
            "language": "en"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "_tag": "SpeechSynthesisError", "provider": "elevenlabs", "reason": "rate-limit" })
    );

    // POST /api/voice/synthesis/math.
    let (status, _, body) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/math",
        Some(&token),
        Some(json!({
            "formulas": [
                { "tex": "E = mc^2", "display": true },
                { "tex": "x^2", "display": false }
            ],
            "language": "en-US"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({ "words": [null, null] })
    );

    // Math validation error -> 400.
    let (status, _, _) = send_req(
        &app,
        Method::POST,
        "/api/voice/synthesis/math",
        Some(&token),
        Some(json!({ "formulas": [], "language": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    mock_server.abort();
}
