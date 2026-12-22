# T36 · Chịu tải khi cả lớp nộp cùng lúc

- **Mức** P0, giai đoạn MVP (đo) và Thử nghiệm (hàng đợi, chỉ làm nếu cần)
- **Ai làm** Agent
- **Trạng thái** Chưa làm
- **Ước lượng** 1 ngày đo + 3 ngày hàng đợi
- **Phụ thuộc** T23-2 (Gemini thật), T28-1 (bản trên mạng)
- **Change OpenSpec** Chưa có. Mở change khi T36-1 cho thấy cần T36-2.
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Hiện máy chủ chỉ chấm bằng máy 4 bài cùng lúc (`Semaphore::new(4)` + `try_acquire` trong `routes/practice.rs`). Bài thứ 5 trở đi bị chấm theo từ khoá ngay. Một lớp 40 em nộp đề thi thử là hàng trăm lượt chấm trong 1–2 phút. Xem tab System design, dòng Message Queue.

- **T36-1:** đo trên bản trên mạng: 40 bài × 5 câu trong 2 phút.
- **T36-2:** nếu quá 5% bài rơi về từ khoá, xếp hàng việc chấm ngay trong Postgres (không cần Kafka). HS thấy “đang chấm” rồi nhận kết quả.

## Xong khi

- [ ] T36-1: có bảng số liệu (TC-140-1).
- [ ] T36-2 (nếu làm): TC-141-1, TC-141-2 đạt.
