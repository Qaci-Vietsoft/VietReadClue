# T29 · Chuẩn bị thử nghiệm: đồng ý của PH, bốn chỉ số, đề trước/sau và trang đặt trước

- **Mức** P0, đợt F, tuần 4 (trước thử nghiệm 20 HS ở tuần 5–6)
- **Ai làm** Cả hai (duyệt chính sách với mentor/pháp chế, runbook, dựng bản thử nghiệm là việc của người)
- **Trạng thái** Chưa làm
- **Ước lượng** 1 tuần chuẩn bị + 2 tuần chạy thử nghiệm
- **Phụ thuộc** T28 (công thức triển khai, chế độ giả lập), T14. Dùng dữ liệu của T27, T31 (2 đề tương đương), T32/T25, T33, T34 và báo cáo T30.
- **Change OpenSpec** `openspec/changes/prepare-pilot/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Đủ điều kiện pháp lý để nhận dữ liệu của 20 học sinh lớp 9 thật (Luật BVDLCN 91/2025, NĐ 356/2025) và đo được bốn ngưỡng quyết định ở phụ lục E (GV tiết kiệm ≥ 30% thời gian, AI khớp GV ≥ 85%, quay lại ngày 7 ≥ 40%, ≥ 30% PH chấp nhận 79.000đ/tháng) cùng tỉ lệ duyệt và điểm trước/sau, với tử số, mẫu số rõ ràng và không ghi nội dung bài làm.

## Xong khi

- [ ] Chính sách quyền riêng tư và mẫu phiếu đã được mentor/pháp chế duyệt, trang `/chinh-sach` hiện phiên bản và ngày duyệt; chưa đặt phiên bản thì GV không xác nhận được và lớp thật không lưu bài làm.
- [ ] HS vào lớp thật ở trạng thái chờ cho tới khi GV xác nhận phiếu (hình thức, kênh nhận báo cáo); lúc chờ bài được chấm nhưng không lưu; lớp thử nghiệm có 100% HS đã xác nhận ("20/20 đã xác nhận").
- [ ] "Rút đồng ý và xoá", yêu cầu xoá từ trang chính sách (GV xác minh rồi thực hiện) và xoá tài khoản GV đều xoá hết bài làm, báo cáo, hồ sơ đồng ý và sự kiện của HS liên quan; nhật ký xoá không có biệt danh.
- [ ] `pilot enroll`/`group` gán mã giả, thứ tự đề A/B nửa–nửa, chia hai nhóm phân tầng theo đề trước; bảng `events` chỉ có mã giả, nhóm, loại, thời điểm.
- [ ] Trang thống kê (khoá vận hành) hiện E1, tỉ lệ ý sửa và độ phủ, E3 chung và theo nhóm, tỉ lệ duyệt câu AI soạn, chênh điểm trước/sau và E4 chốt sau 72 giờ, mỗi số có tử/mẫu/thiếu dữ liệu, khớp ví dụ trong spec.
- [ ] Trang "Đặt trước gói 79.000đ/tháng" ghi "chưa thu tiền", chọn chấp nhận/từ chối rồi mới mời đặt trước, không có dữ liệu HS; diễn tập toàn luồng trên bản `readclue-pilot` đến `pilot end` thành công.

## Tệp liên quan

- [Change OpenSpec `prepare-pilot`](../openspec/changes/prepare-pilot/) (proposal, spec `platform/parental-consent` và `platform/pilot-metrics`, design, tasks)
- Mã dự kiến: `server/migrations/0009_consent_pilot.sql`, `server/crates/readclue-server/src/routes/{consent.rs,pilot.rs}`, `src/bin/pilot.rs`, `web/src/pages/{Policy,PilotStats,Preorder}.tsx`
- Tài liệu sẽ viết: `docs/chinh-sach-quyen-rieng-tu.md`, `docs/phieu-dong-y.md`, `docs/pilot-runbook.md`
- [UC-07, phụ lục E (E1–E4)](../docs/use-cases.md)
- [Đợt F](../docs/roadmap.md)
- [T14, T15 và bảng ticket](README.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T29-1 | Draft | Chính sách dữ liệu và phiếu đồng ý | FR-130 | 1 | — (việc người, bắt đầu ngay vì chờ duyệt lâu) |
| T29-2 | Thử nghiệm | Đồng ý phụ huynh, rút và xoá | FR-131, FR-132 | 2, 3 | T29-1, T27-2 |
| T29-3 | Thử nghiệm | Ghi danh, sự kiện ẩn danh, thống kê | FR-133, FR-134 | 4, 5, 6 | T29-2, T31-3 |
| T29-4 | Thử nghiệm | Trang đặt trước, bản thử nghiệm | FR-135, FR-136 | 7, 8, 9 | T30-2, T28-1 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
