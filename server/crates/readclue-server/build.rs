//! `sqlx::migrate!` nhúng thư mục migration lúc biên dịch; không có dòng này thì thêm tệp .sql mới mà
//! không sửa mã Rust sẽ ra bản dựng thiếu migration.
fn main() {
    println!("cargo:rerun-if-changed=../../migrations");
}
