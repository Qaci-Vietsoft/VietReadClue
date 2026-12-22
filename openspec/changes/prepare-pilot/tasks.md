# Tasks

Bắt đầu sau khi T28 (`deploy-demo`) merge; nhóm 1 (việc của người) bắt đầu ngay, trước tuần 4. Lệnh máy chủ chạy trong `server/` với `READCLUE_TEST_DATABASE_URL`, lệnh web trong `web/`. Mọi test chỉ số dùng số liệu dựng tay khớp ví dụ trong spec.

## 1. Pháp lý và văn bản (Người)

- [ ] 1.1 (Người) Viết nháp `docs/chinh-sach-quyen-rieng-tu.md` (dữ liệu thu, mục đích, ai xem, nơi xử lý gồm nhà cung cấp mô hình ở nước ngoài sau PII Shield, thời hạn lưu, rút lại và xoá, liên hệ) và `docs/phieu-dong-y.md` (mẫu phiếu giấy/biểu mẫu, có ô kênh nhận báo cáo); kiểm bằng đối chiếu từng mục với requirement "Trang chính sách quyền riêng tư công khai"
- [ ] 1.2 (Người) Gửi mentor/pháp chế duyệt theo Luật BVDLCN 91/2025 và NĐ 356/2025, gồm câu hỏi chuyển dữ liệu ra nước ngoài khi chấm bằng mô hình, thời hạn lưu sau thử nghiệm, thời hạn xử lý yêu cầu xoá, và chọn cách xác nhận (trạng thái chờ hay GV nhập danh sách trước, design mục 1); kiểm bằng văn bản duyệt có ngày, ghi số phiên bản vào PR
- [ ] 1.3 (Người) Viết `docs/pilot-runbook.md`: thứ tự từ duyệt chính sách đến `pilot end` (design Migration Plan), lịch ngày 1/7/14, họp nhanh hằng ngày, kênh góp ý, sửa lỗi trong 24 giờ, mốc tuần 0 của GV; kiểm bằng một người khác trong nhóm đọc và nêu lại được các bước

## 2. Đồng ý của phụ huynh (máy chủ)

- [ ] 2.1 Thêm `server/migrations/0009_consent_pilot.sql` đúng design mục 3 (mọi khoá ngoại tới học sinh, bài làm, lớp, GV là `ON DELETE CASCADE`; `events` không khoá ngoại); kiểm bằng chạy migration trên cơ sở dữ liệu trống và trên bản sao có dữ liệu 0001–0008 không lỗi
- [ ] 2.2 Đọc `READCLUE_POLICY_VERSION`, `READCLUE_POLICY_APPROVED_ON` vào `AppState`; thêm `routes/consent.rs` với xác nhận phiếu `POST /api/teacher/classes/:id/members/:member_id/consent {form_kind, report_channel}` (GV sở hữu lớp, `Authorization: Bearer`); thiếu phiên bản chính sách trả 403; test API scenario "Chưa có chính sách đã duyệt", "Xác nhận phiếu giấy" và "Không có trường họ tên phụ huynh"; kiểm bằng `cargo test --test api consent`
- [ ] 2.3 Viết `member_may_store` và dùng ở mọi chỗ ghi bài làm (bài luyện, lần sửa T26, đề thi thử T31) và ở `consent_channel` của T30; phản hồi chấm có `stored: false` khi chờ; bỏ qua ở chế độ dữ liệu giả lập; test API scenario "Học sinh chờ nộp bài giao" (không có hàng `submissions`) và T30 khoá gửi khi kênh là `khong`; kiểm bằng `cargo test --test api consent`
- [ ] 2.4 Việc nền mỗi giờ xoá thành viên chờ quá 7 ngày, ghi `deletion_log` loại `het_han_cho`; test API dựng thành viên chờ 8 ngày (scenario "Chờ quá hạn"); kiểm bằng `cargo test --test api consent`
- [ ] 2.5 Viết hàm xoá chung (xoá `events` theo `pseudo_id`, ghi `deletion_log` không biệt danh, xoá `class_members`) cho "Rút đồng ý và xoá", xoá HS của T27, chờ quá hạn và xoá tài khoản GV; test API scenario "Rút đồng ý giữa thử nghiệm" (không còn bài làm, báo cáo, hồ sơ, sự kiện; nhật ký không có biệt danh); kiểm bằng `cargo test --test api consent`
- [ ] 2.6 Thêm yêu cầu xoá từ trang chính sách `POST /api/deletion-requests {code, nickname}` (không tự xoá, giới hạn theo IP), danh sách yêu cầu cho GV sở hữu lớp và nút thực hiện gọi hàm xoá chung; test API scenario "Yêu cầu từ người không phải phụ huynh" và "Giáo viên xử lý yêu cầu"; kiểm bằng `cargo test --test api deletion_request`
- [ ] 2.7 Thêm xem trước và xoá tài khoản GV (design mục 10): trả `{so_lop, so_hoc_sinh}`, xác nhận rồi xoá; test API scenario "Giáo viên có hai lớp xoá tài khoản"; kiểm bằng `cargo test --test api teacher_delete`

## 3. Đồng ý của phụ huynh (giao diện)

- [ ] 3.1 Thêm `web/src/pages/Policy.tsx` ở `/chinh-sach` hiển thị nội dung đã duyệt, phiên bản, ngày duyệt, nút tải mẫu phiếu và biểu mẫu yêu cầu xoá; liên kết từ trang vào lớp và chân trang; test vitest có đủ các mục; kiểm bằng `npm test`
- [ ] 3.2 Trong trang lớp của GV: danh sách "đang chờ xác nhận" với nút xác nhận (chọn hình thức phiếu, kênh nhận báo cáo), dòng "x/y đã xác nhận", nút "Rút đồng ý và xoá" có hộp xác nhận, danh sách yêu cầu xoá; trang lớp của HS chờ hiện "đang chờ thầy cô xác nhận phiếu của bố mẹ"; kiểm thủ công ở 390px và 1280px trên bản chạy ở máy, scenario "Kiểm tỉ lệ xác nhận" hiện "20/21 đã xác nhận" với dữ liệu dựng

## 4. Ghi danh, nhóm và đề trước/sau

- [ ] 4.1 Viết lệnh `server/crates/readclue-server/src/bin/pilot.rs` với `enroll` (từ chối khi còn thành viên chờ, gán `exam_order` nửa AB nửa BA, đánh dấu bắt đầu muộn cho em xác nhận sau ngày 1); test API scenario "Lớp còn học sinh chờ xác nhận", "Học sinh vào muộn", "Đảo thứ tự đề"; kiểm bằng `cargo test --test api pilot_enroll`
- [ ] 4.2 Thêm `pilot group` (chỉ em nộp đề trước ngày 1, phân tầng hai nửa theo điểm lần đầu qua `effective_submission_scores`, xáo trộn rồi chia xen kẽ); test scenario "Chia 20 học sinh" với hạt giống cố định; kiểm bằng `cargo test --test api pilot_group`
- [ ] 4.3 Thêm `pilot` vào phản hồi trang lớp của HS (`nhom`, đề trước/sau theo `exam_order`, mở đề sau ở ngày 14); nhóm `tu_chon` không nhận bài giao (máy chủ lọc), web hiện nhiệm vụ hôm nay (T34); test API scenario "Nhóm tự chọn mở trang lớp"; kiểm bằng `cargo test --test api pilot_group` và `npm test`

## 5. Sự kiện ẩn danh

- [ ] 5.1 Viết `record_event` và gọi ở nộp đề trước/sau, nộp đề thi thử, xem gợi ý (T26), sửa bài (T26), nộp bài luyện được lưu; thêm `POST /api/pilot/events {kind}` bằng thẻ học sinh cho tự luyện và ôn câu sai trên máy (chỉ loại phía HS, giờ máy chủ, 60/giờ/em); test API scenario "Học sinh lớp thử nghiệm tự luyện" (có sự kiện, không có bài làm, không có trường biệt danh hay nội dung) và "Học sinh ngoài lớp thử nghiệm"; kiểm bằng `cargo test --test api pilot_events`
- [ ] 5.2 Web gửi sự kiện tự luyện cho thành viên lớp thử nghiệm sau mỗi lần nộp bài tự chọn hoặc ôn câu sai trong `progress.ts`/`pages/Practice.tsx`, không gửi gì khi không ở lớp thử nghiệm; test vitest kiểm có/không gọi API; kiểm bằng `npm test`

## 6. Thống kê

- [ ] 6.1 Thêm `routes/pilot.rs` với `GET /api/pilot/stats?class=` khoá `x-pilot-key` (`READCLUE_PILOT_KEY` ≥ 12 ký tự, chưa đặt thì 403 chức năng chưa bật); mỗi chỉ số trả `{tu, mau, ty_le, nguong, thieu}`; test API scenario "Giáo viên mở trang thống kê" và kiểm phản hồi không có biệt danh; kiểm bằng `cargo test --test api pilot_stats`
- [ ] 6.2 Viết E3 quay lại ngày 7 (chung, theo nhóm, bắt đầu muộn báo riêng); test scenario "Tính ngày 7" (9/20) và "Theo nhóm" (6/10, 3/10); kiểm bằng `cargo test --test api pilot_stats::ngay7`
- [ ] 6.3 Viết nhập mốc tuần 0 và điều chỉnh phút (`teacher_baselines`, `teacher_time_adjust`) cho GV lớp thử nghiệm, và E1 từ `passages.pasted_at`/`first_assigned_at`, `assignments.reviewed_at` (gộp khoảng chồng, trung vị); test scenario "Tính phần trăm tiết kiệm" (35%) và "Thiếu mốc cũ"; kiểm bằng `cargo test --test api pilot_stats::e1`
- [ ] 6.4 Viết tỉ lệ ý sửa và độ phủ từ `answer_item_reviews`, tỉ lệ duyệt câu AI soạn từ `questions.edited_before_review`, chênh điểm đề trước/sau; test scenario "Tỉ lệ ý sửa" (12/150, 150/200), "Tỉ lệ duyệt" (30/15/5 trên 50), "Học sinh bỏ đề sau" (18 em, 2 bỏ dở); kiểm bằng `cargo test --test api pilot_stats::e2`
- [ ] 6.5 Thêm `web/src/pages/PilotStats.tsx` (nhập khoá vận hành, bảng chỉ số dạng "8/20 (40%) · ngưỡng 40% · thiếu dữ liệu 0", tỉ lệ xác nhận UC-07); test vitest scenario "Chỉ số hiện tử và mẫu"; kiểm bằng `npm test`

## 7. Trang đặt trước và đo giá

- [ ] 7.1 Thêm `pilot price` và tạo `price_offers` (mã 128 bit, chỉ lưu băm) khi GV bấm "Đã gửi" ở báo cáo T30 của lớp đang mở giá; văn bản chép của T30 thêm dòng liên kết `/dat-truoc/<mã>` tách khỏi nội dung báo cáo; nút "Gửi lỗi"; test API tạo đúng một lời mời mỗi hộ; kiểm bằng `cargo test --test api preorder`
- [ ] 7.2 Thêm `GET/POST /api/preorder/:code` (tăng lượt xem, ghi lựa chọn cuối, đặt trước riêng, `late` sau 72 giờ) và `web/src/pages/Preorder.tsx` (quyền lợi, "chưa thu tiền", chấp nhận/từ chối rồi mới mời đặt trước, không dữ liệu học sinh, không ô thanh toán); test scenario "Phụ huynh mở liên kết", "Chấp nhận rồi đặt trước", "Đổi lựa chọn"; kiểm bằng `cargo test --test api preorder` và `npm test`
- [ ] 7.3 Viết E4 trong thống kê; test scenario "Chốt sau 72 giờ" (6/19, 1 gửi lỗi, 1 muộn) và hiện lượt xem, số đặt trước; kiểm bằng `cargo test --test api pilot_stats::e4`

## 8. Kết thúc và triển khai

- [ ] 8.1 Thêm `pilot end`: chốt số liệu vào bảng tổng hợp rồi xoá `pilot_members` của lớp, `pilot_teachers` không còn lớp thử nghiệm, `price_offers.member_id`; test API scenario "Kết thúc thử nghiệm" (không còn đường nối, thống kê giữ nguyên); kiểm bằng `cargo test --test api pilot_end`
- [ ] 8.2 (Người) Dựng bản `readclue-pilot` theo `deploy/README.md` (Container App riêng, database Neon `readclue_pilot`, không `READCLUE_DEMO_MODE`, có `READCLUE_PILOT_KEY`; `READCLUE_POLICY_VERSION` chỉ đặt sau 1.2); kiểm bằng `/api/health` trả `demo=false` và chạy `seed --demo` trên bản này bị từ chối
- [ ] 8.3 Diễn tập toàn luồng trên bản thử nghiệm với 3 tài khoản thử (GV xác nhận, enroll, đề trước, group, sự kiện, báo cáo kèm giá, phản hồi giá, rút đồng ý một em, `pilot end`), rồi xoá lớp diễn tập; kiểm bằng ảnh chụp trang thống kê trước/sau từng bước gắn vào PR

## 9. Kiểm tổng

- [ ] 9.1 `openspec validate prepare-pilot --strict` qua; `cargo test` (có `READCLUE_TEST_DATABASE_URL`) và `npm test` xanh trong CI; `cargo test -p llm-gateway` (`no_bypass.rs`) xanh vì không thêm đường ra mạng

## Workflow follow-up

- Sau khi merge: `openspec archive prepare-pilot`, rồi chuyển `openspec/specs/parental-consent/` và `openspec/specs/pilot-metrics/` mới sinh vào `openspec/specs/platform/` (lệnh archive ghi một cấp).
- Cập nhật T14 (phần xác minh PH, rút lại, xoá), T15 và T29 trong `tickets/README.md`; bảng đợt trong `docs/roadmap.md`.
