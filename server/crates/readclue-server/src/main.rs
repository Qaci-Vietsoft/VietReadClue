use std::net::SocketAddr;

use anyhow::Context;
use axum::http::{header, HeaderValue, Method};
use readclue_server::attempt::AttemptKey;
use readclue_server::auth::auth_from_env;
use readclue_server::consent::{purge_expired, Consent};
use readclue_server::{ai_grading_from_env, exam_bank_preview_from_env, gate, gateway_from_env, router, AppState, BudgetConfig, Tutor};
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).init();

    let url = std::env::var("DATABASE_URL").context("thiếu DATABASE_URL (xem server/.env.example)")?;
    let pool = PgPoolOptions::new().max_connections(10).connect(&url).await.context("không kết nối được PostgreSQL")?;
    sqlx::migrate!("../../migrations").run(&pool).await.context("chạy migration")?;

    let gateway = gateway_from_env()?;
    let ai_grading = ai_grading_from_env();
    let model = std::env::var("READCLUE_LLM_MODEL").unwrap_or_default();
    let budget = BudgetConfig::from_env();
    if gateway.is_none() {
        tracing::info!("chưa cấu hình mô hình: trả lời ngắn chấm theo từ khoá rubric");
    } else {
        tracing::info!(
            ai_grading,
            %model,
            daily_cap = budget.daily_cap,
            per_min = budget.per_min,
            concurrency = budget.concurrency,
            proxy_secret = budget.proxy_secret.is_some(),
            "đã cấu hình mô hình; AI chấm cho học sinh {}",
            if ai_grading { "bật" } else { "tắt" }
        );
    }
    let auth = auth_from_env();
    if auth.is_none() {
        tracing::info!("chưa cấu hình đăng nhập giáo viên (READCLUE_FIREBASE_PROJECT_ID): đường giáo viên theo tài khoản trả 503");
    }
    let demo = gate::demo_mode_from_env();
    if demo {
        tracing::warn!("READCLUE_DEMO_MODE: chế độ dữ liệu giả lập, học sinh không vào lớp được");
    }
    let proxy_secret = gate::proxy_secret_from_env();
    if proxy_secret.is_some() {
        tracing::info!("đã bật khoá cổng web (READCLUE_PROXY_SECRET): /api/* chỉ nhận yêu cầu qua Cloudflare Pages");
    }
    let exam_bank_preview = exam_bank_preview_from_env();
    if exam_bank_preview {
        tracing::warn!("READCLUE_EXAM_BANK_PREVIEW: xem trước kho đề, học sinh thấy cả văn bản chưa rõ quyền sử dụng (chỉ dùng ở máy nội bộ)");
    }
    let version = gate::version_from_env();
    tracing::info!(%version, "phiên bản");
    let attempt_key = AttemptKey::from_env().context("đọc READCLUE_ATTEMPT_SECRET")?;
    let consent = Consent::from_env(demo);
    match (&consent.policy, consent.enforce) {
        (_, false) => {}
        (Some(p), _) => tracing::info!(version = %p.version, approved_on = %p.approved_on, "chính sách quyền riêng tư"),
        (None, _) => tracing::warn!("chưa đặt READCLUE_POLICY_VERSION/READCLUE_POLICY_APPROVED_ON: bài làm trong lớp được chấm nhưng KHÔNG lưu"),
    }
    let tutor = Tutor::from_env()?;
    if tutor.on {
        tracing::warn!(co_giong = tutor.voice.is_some(), "READCLUE_TUTOR: học sinh hỏi được cô ảo, AI trả lời trong phạm vi bài đọc");
    }
    if tutor.explain {
        tracing::warn!("READCLUE_EXPLAIN: AI sinh thêm lời giải khi học sinh bấm Chưa hiểu");
    }
    let state = AppState::new(pool, gateway)
        .with_tutor(tutor)
        .with_consent(consent)
        .with_pilot_key(std::env::var("READCLUE_PILOT_KEY").ok())
        .with_ai_grading(ai_grading)
        .with_budget(budget)
        .with_model_name(&model)
        .with_auth(auth)
        .with_demo(demo)
        .with_version(version)
        .with_proxy_secret(proxy_secret)
        .with_attempt_key(attempt_key)
        .with_exam_bank_preview(exam_bank_preview);
    // Mỗi giờ xoá học sinh chờ xác nhận quá hạn.
    let (pool, consent) = (state.pool.clone(), state.consent.clone());
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match purge_expired(&pool, &consent).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(n, "đã xoá học sinh chờ xác nhận quá 7 ngày"),
                Err(error) => tracing::warn!(%error, "xoá học sinh chờ quá hạn"),
            }
        }
    });
    let mut app = router(state);

    if let Ok(dir) = std::env::var("READCLUE_WEB_DIR") {
        if !dir.trim().is_empty() {
            let index = format!("{dir}/index.html");
            app = app.fallback_service(ServeDir::new(&dir).fallback(ServeFile::new(index)));
        }
    }
    // Chỉ cho phép trang web chạy bằng Vite ở máy cá nhân gọi chéo nguồn.
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_static("http://localhost:5173"))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, "x-member-token".parse()?, "x-reviewer-key".parse()?, "x-pilot-key".parse()?]);
    app = app.layer(cors);

    let addr: SocketAddr = std::env::var("READCLUE_ADDR").unwrap_or_else(|_| "127.0.0.1:8090".into()).parse()?;
    tracing::info!(%addr, "ReadClue đang chạy");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    // Địa chỉ kết nối dùng cho giới hạn theo IP (tra mã lớp, lời gọi mô hình của người tự luyện).
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).with_graceful_shutdown(async { let _ = tokio::signal::ctrl_c().await; }).await?;
    Ok(())
}
