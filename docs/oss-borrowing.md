# Mượn gì từ dự án mã nguồn mở

Tra ngày 18/12/2026: chưa có dự án mã nguồn mở nào làm trọn việc "luyện đọc hiểu theo cấp độ, có thích ứng, chấm trả lời
ngắn, tô câu căn cứ". Vì vậy ReadClue không fork một dự án mà **dựng trên stack của VietNotion** và lấy phần mạnh của
từng dự án dưới đây. Với giấy phép copyleft (AGPL, MPL) chỉ mượn **ý tưởng và thiết kế**, không chép mã.

| Dự án | Giấy phép | Điểm mạnh | ReadClue lấy gì | Ở đâu trong mã |
|---|---|---|---|---|
| VietNotion (Qaci-Vietsoft) | MIT | Crate tiếng Việt, gateway mô hình che định danh | **Chép mã**: `vn-text`, `pii-shield`, `llm-gateway` (thêm việc `Grade`, `DraftQuestions`; bỏ các bài kiểm riêng của VietNotion) | `server/crates/` |
| ReadTheory | Đóng | Bài xếp mức 8 câu, lên/xuống theo ngưỡng 90/70 | Ý tưởng: xếp mức bậc thang 8 câu, ngưỡng 90/70. Sửa điểm yếu bị chê: chỉ xuống mức khi **hai bài liên tiếp** dưới 70%, lời báo không mang tính phạt | `web/src/progress.ts`, `pages/Placement.tsx` |
| [Oppia](https://github.com/oppia/oppia) | Apache-2.0 | Phản hồi theo từng lỗi sai, không đưa đáp án | Ý tưởng: góp ý gợi mở gắn với từng ý thiếu trong rubric (`goi_y`), không hiện đáp án mẫu cho trả lời ngắn | `server/.../grading.rs` |
| [Hypothesis](https://github.com/hypothesis/h) | BSD-2-Clause | Neo chú thích bằng vị trí + trích dẫn | Ý tưởng: căn cứ lưu **số câu + trích dẫn**; văn bản sửa thì neo lại theo trích dẫn | `server/.../text.rs` (`Anchor`, `reanchor`) |
| [Anki](https://github.com/ankitects/anki) / [FSRS](https://github.com/open-spaced-repetition/fsrs-rs) | AGPL-3.0 / BSD-3-Clause | Ôn lặp lại ngắt quãng | Ý tưởng, bản rút gọn: câu sai quay lại sau 1, 3, 7 ngày (đúng kế hoạch P0). Có thể thay bằng `fsrs-rs` (BSD) khi cần tối ưu theo từng học sinh | `web/src/progress.ts` |
| [ClassQuiz](https://github.com/mawoka-myblock/ClassQuiz) | MPL-2.0 | Vào lớp bằng mã, không cần tài khoản | Ý tưởng: mã lớp 6 ký tự (bỏ ký tự dễ nhầm), học sinh chỉ cần biệt danh | `server/.../api.rs` (`new_class_code`, `join_class`) |
| [LearnHouse](https://github.com/learnhouse/learnhouse) | AGPL-3.0 | LMS có lớp, khoá học, AI | Tham khảo bố cục bảng điều khiển giáo viên; không chép mã | `web/src/pages/Teacher.tsx` |
| Azota | Đóng | Giáo viên giao bài, theo dõi nộp bài | Ý tưởng: giao bài từ kho, đếm số học sinh đã nộp (P0); nhập đề, nhắc bài để P1 (T18) | `pages/Teacher.tsx` |
| NotebookLM | Đóng | Soạn câu hỏi từ tài liệu, có trích dẫn | Ý tưởng: AI soạn câu hỏi kèm số câu căn cứ, nhưng **luôn vào hàng chờ duyệt** | `api.rs` (`draft_questions`), `pages/ReviewQuestions.tsx` |

Thư viện dùng trực tiếp (giấy phép dễ dãi): axum, sqlx, tokio, serde (MIT/Apache-2.0); React, React Router, Vite (MIT);
phông Be Vietnam Pro (OFL-1.1).
