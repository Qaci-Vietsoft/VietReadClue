use std::net::SocketAddr;

use anyhow::Context;
use axum::http::{header, HeaderValue, Method};
use readclue_server::auth::auth_from_env;
use readclue_server::{ai_grading_from_env, gateway_from_env, router, AppState, BudgetConfig};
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
    let state = AppState::new(pool, gateway).with_ai_grading(ai_grading).with_budget(budget).with_model_name(&model).with_auth(auth);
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
        .allow_methods([Method::GET, Method::POST, Method::PATCH])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, "x-teacher-key".parse()?, "x-member-token".parse()?, "x-reviewer-key".parse()?]);
    app = app.layer(cors);

    let addr: SocketAddr = std::env::var("READCLUE_ADDR").unwrap_or_else(|_| "127.0.0.1:8090".into()).parse()?;
    tracing::info!(%addr, "ReadClue đang chạy");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    // Địa chỉ kết nối dùng cho giới hạn mỗi phút của người tự luyện (chỉ nằm trong bộ nhớ).
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).with_graceful_shutdown(async { let _ = tokio::signal::ctrl_c().await; }).await?;
    Ok(())
}
