# Tasks

Bắt đầu khi T31 (`add-mock-exam`), T33 (`add-class-grading-review`) và T26 (`add-revise-loop`) đã merge hoặc đã chốt bảng dữ liệu trong `design.md` của chúng; T27 phải merge trước nhóm 2. Lệnh test máy chủ chạy trong `server/` với `READCLUE_TEST_DATABASE_URL`, lệnh web chạy trong `web/`.

## 1. Tính báo cáo (hàm thuần)

- [ ] 1.1 Tạo `server/crates/readclue-server/src/report.rs` với cấu trúc đầu vào (câu: kỹ năng, thể loại, loại câu, điểm lần đầu/lần sửa, danh sách ý `dat` lần đầu/lần sửa kèm gợi ý; đề thi thử: tên mẫu, thang từng câu) và đầu ra (phần điểm, phần kỹ năng, việc tuần tới, tổng câu quan sát); khai báo `mod report` trong `lib.rs`; kiểm bằng `cargo build -p readclue-server`
- [ ] 1.2 Viết điểm đề thi thử theo design mục 3 (lần nộp muộn nhất trong tuần, thang của đề, phán định sau GV kiểm, điểm sau sửa tách riêng, định dạng "2,5/4"); test đơn vị cho scenario "Có đề thi thử trong tuần", "Giáo viên đổi phán định một ý" (giảm 0,5) và "Đề theo thang khác" (/3); kiểm bằng `cargo test -p readclue-server report::diem`
- [ ] 1.3 Viết chọn ô yếu nhất (`MIN_OBS = 3`, hoà theo số câu rồi thứ tự kỹ năng), đếm câu thiếu ý, câu tự bổ sung đúng, ví dụ thiếu ý bằng gợi ý; test scenario "Báo kỹ năng yếu theo mẫu" (3 câu, thiếu 2, sửa đúng 1) và "Không lộ từ khoá"; kiểm bằng `cargo test -p readclue-server report::ky_nang`
- [ ] 1.4 Viết quy tắc thiếu dữ liệu: phần điểm và phần kỹ năng ghi "chưa đủ bài để nhận xét", tổng câu quan sát luôn có; test scenario "Học sinh chưa làm bài nào trong tuần" và "Có bài luyện nhưng chưa có đề thi thử"; kiểm bằng `cargo test -p readclue-server report::thieu`
- [ ] 1.5 Viết chọn việc tuần tới (bài đã duyệt cùng thể loại, chưa nộp, ưu tiên bài đã giao) và bảng 3 thao tác đọc theo kỹ năng; dựng văn bản thuần theo mẫu phụ lục C kèm câu "điểm ước tính trên bài đã làm, không dự báo điểm thi thật"; test so khớp nguyên văn một báo cáo mẫu; kiểm bằng `cargo test -p readclue-server report`

## 2. Lưu, quyền và route

- [ ] 2.1 Thêm `server/migrations/0008_parent_reports.sql` đúng design mục 4 (khoá ngoại `reviewed_by` tới bảng GV của T27, `ON DELETE CASCADE` theo `class_members`); kiểm bằng `cargo run --bin seed -- ../content/seed` trên cơ sở dữ liệu trống chạy hết migration không lỗi
- [ ] 2.2 Viết bộ đọc dữ liệu tuần của một học sinh từ bảng của T26/T31 và `effective_submission_scores`, `answer_item_reviews` của T33 sang cấu trúc đầu vào của `report.rs` và hàm băm số liệu nguồn; test API: nạp 2 học sinh cùng lớp, báo cáo của em này không chứa biệt danh hay số liệu em kia (scenario "Không lẫn dữ liệu bạn cùng lớp"); kiểm bằng `cargo test --test api parent_report`
- [ ] 2.3 Thêm `routes/parent_report.rs` với `GET /api/teacher/classes/:class_id/members/:member_id/report?week=`, `POST .../report/review`, `POST /api/teacher/classes/:class_id/reports/:id/sent` (design mục 5, xác thực `Authorization: Bearer` của T27), đăng ký trong `routes/mod.rs`; test API: GV không sở hữu lớp nhận 404; tuần mặc định là tuần hiện tại giờ Việt Nam; kiểm bằng `cargo test --test api parent_report`
- [ ] 2.4 Chặn "Đã kiểm" khi còn ý của đề thi thử chưa được GV kiểm, trả `pending_items`; lưu bản chốt kèm `version`; khi số liệu đổi sau khi kiểm thì bản cũ giữ nguyên và `GET` báo có số liệu mới; test API scenario "Còn ý AI chấm chưa kiểm" và "Dữ liệu đổi sau khi đã kiểm"; kiểm bằng `cargo test --test api parent_report`
- [ ] 2.5 Viết `consent_channel(member_id)` trả "chưa có kênh phụ huynh đã đồng ý" cho tới khi T29 có hồ sơ đồng ý, và luôn khoá khi chạy ở chế độ dữ liệu giả lập; `sent` từ chối khi bị khoá, chấp nhận khi có kênh (test giả lập kênh Zalo bằng hàm thay thế trong test); test scenario "Chưa có hồ sơ đồng ý" và "Gửi qua Zalo đã đồng ý"; kiểm bằng `cargo test --test api parent_report`
- [ ] 2.6 Test API: xoá học sinh có hai bản báo cáo (một đã gửi) thì `SELECT count(*) FROM parent_reports WHERE member_id = ...` bằng 0 (scenario "Xoá học sinh khỏi lớp"); kiểm bằng `cargo test --test api parent_report`

## 3. Giao diện giáo viên

- [ ] 3.1 Thêm hàm gọi báo cáo trong `web/src/api.ts` và trang `web/src/pages/ParentReport.tsx` (đầu trang biệt danh, lớp, tuần, trạng thái; ba khối Điểm đề thử, Kỹ năng cần luyện, Việc tuần tới; chọn tuần trước/sau); test vitest dựng trang với dữ liệu thiếu và có đủ; kiểm bằng `npm test`
- [ ] 3.2 Thêm nút "Báo cáo PH" ở hàng học sinh trên bảng lớp (`pages/Teacher.tsx`) và route trong `App.tsx`; kiểm thủ công: từ bảng lớp mở báo cáo đúng học sinh đã bấm
- [ ] 3.3 Thêm chọn bài tuần tới khác trong danh sách bài đã duyệt cùng thể loại, nút "Đã kiểm" (khoá kèm số ý còn phải kiểm), nút "Chép nội dung", bản in và nút "Đã gửi qua <kênh>" (khoá kèm lý do); kiểm thủ công trên lớp thử: nội dung chép ra khớp bản đã chốt, nút gửi hiện lý do khoá
- [ ] 3.4 Khẳng định không có tường phí: trang và văn bản chép ra không có nút mua hay yêu cầu đăng ký; test vitest tìm không thấy chữ "mua", "thanh toán" trong trang báo cáo (scenario "Phụ huynh từ chối giá"); kiểm bằng `npm test`
- [ ] 3.5 Kiểm thủ công ở 390px và 1280px trên dữ liệu lớp thử có cả học sinh chưa có bài: không cuộn ngang, đủ ba khối, trường hợp thiếu dữ liệu hiện "chưa đủ bài để nhận xét"; đính ảnh chụp vào PR

## 4. Kiểm tổng

- [ ] 4.1 `openspec validate add-parent-report --strict` qua; `cargo test` (có `READCLUE_TEST_DATABASE_URL`) và `npm test` xanh trong CI
- [ ] 4.2 Đọc to một báo cáo thật dựng từ dữ liệu lớp thử với một GV Ngữ văn (việc của người): GV hiểu điểm lần đầu, kỹ năng yếu và việc tuần tới mà không cần giải thích thêm; ghi góp ý vào PR

## Workflow follow-up

- Sau khi merge: `openspec archive add-parent-report`, rồi chuyển thư mục `openspec/specs/parent-report/` mới sinh vào `openspec/specs/classroom/parent-report/` (lệnh archive ghi một cấp).
- Cập nhật trạng thái T30 trong `tickets/README.md` và bảng đợt trong `docs/roadmap.md`.
