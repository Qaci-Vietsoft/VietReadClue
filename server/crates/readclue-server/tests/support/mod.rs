//! Hạ tầng test API dùng chung: cơ sở dữ liệu tạm và gọi router không cần mở cổng.
//!
//! Cần `READCLUE_TEST_DATABASE_URL` trỏ tới một máy Postgres có quyền tạo cơ sở dữ liệu. Không
//! đặt biến này thì test bỏ qua (in ra lý do).

#![allow(dead_code)]

use std::borrow::Cow;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use readclue_server::content::{upsert, SeedPassage};
use serde_json::Value;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use tower::ServiceExt;

pub struct TestDb {
    admin_url: String,
    name: String,
    pub pool: PgPool,
}

/// Mọi migration của máy chủ.
pub fn migrator() -> Migrator {
    sqlx::migrate!("../../migrations")
}

/// Chỉ các migration có số hiệu nhỏ hơn hoặc bằng `version` (để thử nâng cấp từ dữ liệu cũ).
pub fn migrator_up_to(version: i64) -> Migrator {
    let mut m = migrator();
    m.migrations = Cow::Owned(m.migrations.iter().filter(|x| x.version <= version).cloned().collect());
    m
}

impl TestDb {
    /// Cơ sở dữ liệu mới đã chạy mọi migration và nạp ngữ liệu mẫu.
    pub async fn new() -> Option<Self> {
        let db = Self::empty().await?;
        migrator().run(&db.pool).await.unwrap();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
            upsert(&db.pool, &p, true).await.unwrap();
        }
        Some(db)
    }

    /// Cơ sở dữ liệu trống, chưa chạy migration nào.
    pub async fn empty() -> Option<Self> {
        let Ok(admin_url) = std::env::var("READCLUE_TEST_DATABASE_URL") else {
            eprintln!("bỏ qua: chưa đặt READCLUE_TEST_DATABASE_URL");
            return None;
        };
        let name = format!("readclue_test_{}", uuid::Uuid::new_v4().simple());
        let mut admin = PgConnection::connect(&admin_url).await.expect("kết nối Postgres quản trị");
        sqlx::query(&format!("CREATE DATABASE {name}")).execute(&mut admin).await.unwrap();
        let url = replace_db(&admin_url, &name);
        let pool = PgPoolOptions::new().max_connections(5).connect(&url).await.unwrap();
        Some(Self { admin_url, name, pool })
    }

    pub async fn drop(self) {
        self.pool.close().await;
        let mut admin = PgConnection::connect(&self.admin_url).await.unwrap();
        let _ = sqlx::query(&format!("DROP DATABASE {} WITH (FORCE)", self.name)).execute(&mut admin).await;
    }
}

fn replace_db(url: &str, name: &str) -> String {
    let (base, rest) = url.rsplit_once('/').expect("URL có tên cơ sở dữ liệu");
    let query = rest.split_once('?').map(|(_, q)| format!("?{q}")).unwrap_or_default();
    format!("{base}/{name}{query}")
}

pub struct App(pub axum::Router);

impl App {
    pub async fn call(&self, method: &str, path: &str, body: Option<Value>, headers: &[(&str, &str)]) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let req = match body {
            Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())).unwrap(),
            None => req.body(Body::empty()).unwrap(),
        };
        let res = self.0.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }
}

/// Bài "Bánh trôi nước" như kho cũ, khi bài luyện còn trắc nghiệm: mã văn bản và 5 câu đã duyệt (3 trắc
/// nghiệm đáp án 3, 2, 3; câu 4 "tấm lòng son" và câu 5 tự luận). Học sinh không còn được giao câu trắc
/// nghiệm mới, nhưng lần làm đang dở và bài đã nộp có câu ấy vẫn phải chấm, sửa và đọc được.
pub async fn banh_troi_cu(pool: &PgPool) -> (String, Vec<String>) {
    let p: SeedPassage = serde_json::from_str(include_str!("../fixtures/trac-nghiem-cu/banh-troi-nuoc.json")).unwrap();
    let id = upsert(pool, &p, true).await.unwrap();
    let q: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM questions WHERE passage_id = $1 AND status = 'approved' ORDER BY position").bind(id).fetch_all(pool).await.unwrap();
    assert_eq!(q.len(), 5);
    (id.to_string(), q.iter().map(ToString::to_string).collect())
}
