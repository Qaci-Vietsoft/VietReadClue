# Ticket ReadClue

Mỗi việc là một tệp `Txx-*.md` trong thư mục này. Bảng dưới là nơi xem nhanh đã làm tới đâu.

**Cách dùng**
- Bắt đầu một ticket: sửa **Trạng thái** thành `Đang làm`, điền **Người nhận / PR** ở cả tệp ticket và bảng dưới.
- Xong: tick các mục **Xong khi**, đổi trạng thái thành `Xong`, ghi PR đã merge.
- **Ai làm**: `Agent` = việc giao cho agent AI; `Người` = cần thành viên nhóm; `Cả hai` = chia phần trong ticket.
- Chỉ ghi `Xong` khi đã thử trên giao diện thật, không chỉ test xanh.

Lập ngày 18/12/2026 từ `docs/product-brief.md`. Phần **Xong khi** và **Tệp liên quan** của từng ticket sẽ điền khi nhận việc.

## Phase 0: nền móng và quyết định

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T01](T01-dung-khung-repo-may-chu-axum-postgresql-web-react-vite.md) | Dựng khung repo: máy chủ axum + PostgreSQL + web React/Vite + CI | Agent | 1–2 ngày | — | Đang làm | agent, nhánh `feat/p0-khung` |
| [T02](T02-lap-danh-sach-nguon-ngu-lieu-duoc-phep-dung-ban-quyen.md) | Lập danh sách nguồn ngữ liệu được phép dùng (bản quyền) | Người | 1 ngày | — | Chưa làm | |

## Phase 1: nội dung và dữ liệu (P0)

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T03](T03-kho-ngu-lieu-luoc-do-du-lieu-va-nap-120-bai-4-the-loai.md) | Kho ngữ liệu: lược đồ dữ liệu và nạp ~120 bài (4 thể loại × lớp 6–9) | Cả hai | 2–3 ngày | T01, T02 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T04](T04-do-kho-van-ban-am-tiet-do-dai-cau-tu-hiem-va-hieu-chinh.md) | Độ khó văn bản (âm tiết, độ dài câu, từ hiếm) và hiệu chỉnh theo ViMMRC 2.0 | Agent | 2 ngày | T03 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T05](T05-soan-cau-hoi-bang-mo-hinh-lon-theo-khung-3-muc-va-bo-do.md) | Soạn câu hỏi bằng mô hình lớn theo khung 3 mức và bộ đo chất lượng | Cả hai | 2–3 ngày | T03 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T06](T06-giao-vien-duyet-sua-cau-hoi-ai-soan-truoc-khi-vao-kho.md) | Giáo viên duyệt, sửa câu hỏi AI soạn trước khi vào kho | Agent | 1,5 ngày | T05 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T14](T14-thu-khong-tai-khoan-luu-may-dang-nhap-co-cha-me-dong-y.md) | Thử không tài khoản (lưu máy); đăng nhập có cha mẹ đồng ý mới đồng bộ | Cả hai | 2–3 ngày | T01 | Đang làm | agent, nhánh `feat/p0-khung` |

## Phase 2: luyện tập (P0)

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T07](T07-bai-luyen-kieu-de-thi-4-5-cau-trac-nghiem-khoi-dong-tra.md) | Bài luyện kiểu đề thi: 4–5 câu, trắc nghiệm khởi động + trả lời ngắn | Agent | 2 ngày | T03, T06 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T08](T08-smart-highlight-to-cau-can-cu-va-hien-doan-can-cu-dung.md) | Smart Highlight: tô câu căn cứ và hiện đoạn căn cứ đúng khi sai | Agent | 2–3 ngày | T07 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T09](T09-cham-tra-loi-ngan-theo-rubric-phan-hoi-goi-mo-qua-llm-g.md) | Chấm trả lời ngắn theo rubric, phản hồi gợi mở (qua llm-gateway + pii-shield) | Agent | 2–3 ngày | T05, T07 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T12](T12-bai-xep-muc-8-cau-len-xuong-cap-theo-nguong.md) | Bài xếp mức 8 câu, lên/xuống cấp theo ngưỡng | Agent | 2 ngày | T07 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T13](T13-on-cau-sai-quay-lai-sau-1-3-7-ngay.md) | Ôn câu sai: quay lại sau 1, 3, 7 ngày | Agent | 1 ngày | T07 | Đang làm | agent, nhánh `feat/p0-khung` |

## Phase 3: lớp học (P0)

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T10](T10-lop-hoc-tao-lop-ma-lop-giao-bai-tu-kho.md) | Lớp học: tạo lớp, mã lớp, giao bài từ kho | Agent | 2–3 ngày | T07 | Đang làm | agent, nhánh `feat/p0-khung` |
| [T11](T11-bang-diem-lop-theo-ky-nang-the-loai-xem-tra-loi-va-can.md) | Bảng điểm lớp theo kỹ năng × thể loại; xem trả lời và căn cứ đã tô | Agent | 2 ngày | T08, T09, T10 | Đang làm | agent, nhánh `feat/p0-khung` |

## Phase 4: kiểm chứng P0

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T15](T15-thu-nghiem-p0-20-hoc-sinh-2-tuan-do-quay-lai-ngay-7-ti.md) | Thử nghiệm P0: 20 học sinh, 2 tuần, đo quay lại ngày 7, tỉ lệ duyệt, điểm trước/sau | Người | 2 tuần | T08–T14 | Chưa làm | |

## Phase 5: P1, sau khi có người dùng thật

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T16](T16-p1-smart-import-ai-quiz-generator-van-ban-pdf-anh-sau.md) | P1: GV nhập đề từ ảnh rõ. Dán chữ và PDF có lớp chữ đã tách sang T27/D2 ở P0 | Agent | — | T15 | Chưa làm | |
| [T17](T17-p1-phan-tich-hoc-tap-cho-hoc-sinh-va-phu-huynh.md) | P1: Phân tích mở rộng cho HS và PH sau T15. Báo cáo tối thiểu tách sang [T30](T30-bao-cao-phu-huynh-toi-thieu.md) ở P0 | Agent | — | T15 | Chưa làm | |
| [T18](T18-p1-giao-vien-mo-rong-nhap-de-kieu-azota-han-nop-nhac-ba.md) | P1: Giáo viên mở rộng (nhập đề kiểu Azota, hạn nộp, nhắc bài, xuất bảng điểm) | Agent | — | T15 | Chưa làm | |
| [T19](T19-p1-tro-choi-hoa-nhe-chuoi-ngay-muc-tieu-tuan.md) | P1: Trò chơi hoá nhẹ (chuỗi ngày, mục tiêu tuần) | Agent | — | T15 | Chưa làm | |

## Phase 6: P2, khi hạ tầng sẵn

| Ticket | Việc | Ai làm | Ước lượng | Phụ thuộc | Trạng thái | Người nhận / PR |
|---|---|---|---|---|---|---|
| [T20](T20-p2-ai-chay-tren-may-v-eco-local-ai-mo-hinh-nho-tren-die.md) | P2: AI chạy trên máy (V-Eco Local AI, mô hình nhỏ trên điện thoại) | Cả hai | — | T15 | Chưa làm | |
| [T21](T21-p2-ocr-anh-kho-cham-phan-viet-doc-to-van-ban.md) | P2: OCR ảnh khó, chấm phần Viết, đọc to văn bản | Cả hai | — | T15 | Chưa làm | |

## Tình trạng sau nhánh `feat/p0-khung` (18/12/2026)

Đã thử trên giao diện thật (xếp mức, luyện, tô căn cứ, chấm, giáo viên tạo lớp, bảng điểm). Chưa ghi `Xong` vì PR chưa được duyệt và còn các phần dưới.

| Ticket | Đã có | Còn thiếu |
|---|---|---|
| T01 | Workspace Rust, web React/Vite (PWA), Postgres qua docker compose, CI GitHub Actions | Triển khai lên máy chủ thật |
| T03 | Lược đồ + lệnh `seed` có kiểm giấy phép và neo căn cứ; 9 văn bản (4 thể loại, lớp 6–9) | Còn ~110 bài; cần danh sách nguồn từ T02 |
| T04 | Công thức tạm (độ dài câu, tỉ lệ âm tiết ít gặp, độ dài văn bản) | Hiệu chỉnh với ViMMRC 2.0; thay danh sách âm tiết thông dụng bằng bảng tần suất |
| T05 | Lời nhắc soạn câu hỏi 3 mức, đường `/api/review/passages/:id/draft-questions` (luôn vào nháp) | Bộ đo chất lượng; chạy thử với mô hình thật |
| T06 | Trang `/duyet`: sửa câu hỏi, đáp án, rubric, căn cứ; duyệt/nháp/loại; khoá duyệt riêng | Ghi lịch sử sửa |
| T07 | Bài luyện 4–5 câu, trắc nghiệm + trả lời ngắn | |
| T08 | Bấm câu để tô căn cứ; sau khi nộp tô vàng căn cứ đúng; neo bằng số câu + trích dẫn | Tô một phần câu (chọn cụm từ) |
| T09 | Chấm theo từ khoá rubric (không dấu vẫn khớp) + mô hình qua gateway nếu có cấu hình; góp ý gợi mở | Đo độ khớp với điểm giáo viên chấm |
| T10 | Tạo lớp, mã lớp 6 ký tự, khoá giáo viên, vào lớp bằng biệt danh, giao bài có hạn | |
| T11 | Bảng điểm kỹ năng × thể loại; xem từng bài làm với căn cứ học sinh tô và căn cứ đúng | Xuất bảng điểm (T18) |
| T12 | Xếp mức bậc thang 8 câu; lên mức khi trung bình ≥ 90%, xuống khi 2 bài liên tiếp < 70% | Cần nhiều bài hơn ở mỗi mức |
| T13 | Ôn câu sai sau 1, 3, 7 ngày (trên máy học sinh) | |
| T14 | Tự luyện không tài khoản, tiến độ trên máy; vào lớp phải tick phụ huynh đồng ý | Xác minh phụ huynh, rút lại đồng ý, xoá dữ liệu theo yêu cầu, đồng bộ tiến độ |

## Ticket theo giai đoạn (xem tab Ticket trong `docs/readclue-features.xlsx`)

Chia lại ngày 22/12/2026 từ 72 feature. Mỗi ticket là một PR, gồm 1–3 feature, 1–5 ngày công. Mã `T23-1` là phần 1 của T23. File T23 vẫn là mô tả chung và change OpenSpec giữ nguyên; cột “Nhóm task” chỉ ra nhóm nào trong `tasks.md` thuộc ticket đó.

- **Draft:** làm ngay, không chờ ticket nào. Chạy được từ đầu đến cuối với máy chấm giả hoặc dữ liệu mẫu, có test tự động.
- **MVP:** bản dùng cho demo, chạy với Gemini thật và dữ liệu thật.
- **Thử nghiệm:** thêm phần pháp lý, đo và chịu tải cho 20 HS thật.

Trong cùng giai đoạn, 5 luồng chạy song song. Trong một luồng, làm theo thứ tự từ trên xuống. Test case của từng ticket ở tab Test case.

### Draft (56 ngày công)

| Ticket | Việc | Luồng | Feature | Change · nhóm task | Phụ thuộc | Ngày công | Ai làm | Trạng thái |
|---|---|---|---|---|---|---|---|---|
| [T22-1](T22-test-cho-hanh-vi-nen.md) | Test cho các phần đã có | 1 · Chấm bài (máy chủ) | FR-001 | `add-baseline-specs` · 1–6 | — | 2 | agent · PR #3 · v0.1 | Xong |
| [T23-1](T23-cham-tung-y-rubric-bang-gemini.md) | Chấm từng ý bằng máy chấm giả | 1 · Chấm bài (máy chủ) | FR-011 | `add-rubric-item-grading` · 2, 5 | — | 4 | agent · PR #4 · v0.1 | Xong |
| [T24-1](T24-bo-do-chat-luong-cham.md) | Công cụ đo chất lượng chấm | 1 · Chấm bài (máy chủ) | FR-020, FR-021 | `add-grading-eval` · 1, 2 | — (dùng hàm chấm hiện có, đổi sang T23-1 khi merge) | 3,5 | agent · PR #8 · v0.1 | Xong |
| [T23-3](T23-cham-tung-y-rubric-bang-gemini.md) | Màn kết quả theo ý, giải thích đáp án sai | 2 · App học sinh | FR-014, FR-015 | `add-rubric-item-grading` · 1, 6 | — (dùng dữ liệu giả theo mẫu cham_y) | 3,5 |  | Chưa làm |
| [T37-1](T37-giao-dien-theo-vietnotion.md) | Giao diện theo hệ thiết kế của VietNotion | 2 · App học sinh | FR-150 | `(không có change)` · — | — (các ticket web khác chờ ticket này merge) | 4 | agent · PR #6 · v0.1 | Xong |
| [T26-1](T26-vong-sua-goi-y-ba-bac-to-cum-tu.md) | Màn đọc mới | 2 · App học sinh | FR-064 | `add-revise-loop` · 5 (phần màn đọc) | — | 2 | agent · PR #10 · v0.2 | Xong |
| [T26-3](T26-vong-sua-goi-y-ba-bac-to-cum-tu.md) | Tô theo cụm từ | 2 · App học sinh | FR-062 | `add-revise-loop` · 3 | — | 3 | agent · PR #13 · v0.2 | Xong |
| [T31-2](T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md) | Làm đề có đồng hồ | 2 · App học sinh | FR-073 | `add-mock-exam` · 5 | — (dùng đề mẫu giả) | 2,5 | agent · PR #14 · v0.2 | Xong |
| [T34-1](T34-lam-quen-3-buoc-va-nhiem-vu-hom-nay.md) | Làm quen 3 bước, tiến độ theo ô | 2 · App học sinh | FR-100, FR-101 | `add-daily-mission` · 1, 2 | — | 3 | agent · PR #12 · v0.2 | Xong |
| [T27-1](T27-tai-khoan-giao-vien-dang-nhap-google-vao-lop-bang-link.md) | Đăng nhập Google cho GV | 3 · App giáo viên | FR-040 | `add-teacher-accounts` · 1, 2, 3 | — | 3 | agent · PR #5 · v0.1 | Xong |
| [T33-2](T33-bang-diem-ai-can-chu-y-giao-vien-sua-tung-y-xuat-csv.md) | Thẻ “ai cần chú ý” | 3 · App giáo viên | FR-091 | `add-class-grading-review` · 3 | — (dùng bảng điểm hiện có) | 2,5 | agent · PR #11 · v0.2 | Xong |
| [T31-1](T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md) | Mẫu đề thi thử, tách khỏi luyện tập | 4 · Nội dung | FR-070 | `add-mock-exam` · 1, 2, 3 | — | 2,5 | agent · PR #7 · v0.1 | Xong |
| [T24-2](T24-bo-do-chat-luong-cham.md) | GV gán nhãn 80 bài mẫu | 4 · Nội dung | FR-022 | `add-grading-eval` · 4 | — (việc người, bắt đầu ngay vì lâu) | 4 |  | Chưa làm |
| [T25-1](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md) | Danh sách nguồn được phép dùng | 4 · Nội dung | FR-030 | `add-content-pipeline` · 1 | — | 2 |  | Chưa làm |
| [T25-2](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md) | Lệnh soạn đề, nạp và xuất câu đã duyệt | 4 · Nội dung | FR-032, FR-033 | `add-content-pipeline` · 3, 4 | — (merge sau T23-1 vì cùng sửa lời nhắc soạn câu) | 4,5 | agent · PR #9 · v0.1 | Xong |
| [T28-1](T28-trien-khai-demo-lop-mau-kich-ban-7-phut.md) | Đưa bản hiện tại lên mạng | 5 · Hạ tầng, pháp lý | FR-120, FR-121, FR-122 | `deploy-demo` · 1, 2, 3 | — | 5 |  | Chưa làm |
| [T29-1](T29-chuan-bi-thu-nghiem-dong-y-ph-chi-so-dat-truoc.md) | Chính sách dữ liệu và phiếu đồng ý | 5 · Hạ tầng, pháp lý | FR-130 | `prepare-pilot` · 1 | — (việc người, bắt đầu ngay vì chờ duyệt lâu) | 3 |  | Có bản nháp, chờ pháp chế duyệt |
| [T35-1](T35-so-truc-tiep-doi-thu.md) | So trực tiếp với HocKha, Azota, OLM | 5 · Hạ tầng, pháp lý | FR-050 | `(tài liệu)` · — | — (việc người) | 2 |  | Chưa làm |

### MVP (69,5 ngày công)

| Ticket | Việc | Luồng | Feature | Change · nhóm task | Phụ thuộc | Ngày công | Ai làm | Trạng thái |
|---|---|---|---|---|---|---|---|---|
| [T23-2](T23-cham-tung-y-rubric-bang-gemini.md) | Gemini thật, lọc lộ ý, trần lượt gọi | 1 · Chấm bài (máy chủ) | FR-010, FR-012, FR-013 | `add-rubric-item-grading` · 3, 4, 7 | T23-1 | 4,5 |  | Chưa làm |
| [T24-3](T24-bo-do-chat-luong-cham.md) | Đo thật và quyết định bật máy chấm | 1 · Chấm bài (máy chủ) | FR-023 | `add-grading-eval` · 3, 5 | T23-2, T24-1, T24-2 | 1 |  | Chưa làm |
| [T26-2](T26-vong-sua-goi-y-ba-bac-to-cum-tu.md) | Lần làm, khoá điểm, sửa một lần | 1 · Chấm bài (máy chủ) | FR-060, FR-061 | `add-revise-loop` · 1, 2 | T23-1 | 4 | agent · PR #19 | Xong |
| [T26-4](T26-vong-sua-goi-y-ba-bac-to-cum-tu.md) | Gợi ý 3 bậc | 1 · Chấm bài (máy chủ) | FR-063 | `add-revise-loop` · 4 | T26-2, T23-2 | 3 | 24/12 | Xong |
| [T31-4](T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md) | Chấm theo thang điểm đề | 1 · Chấm bài (máy chủ) | FR-072 | `add-mock-exam` · 4 | T23-1, T26-2, T31-1 | 2 |  | Xong, chờ merge |
| [T36-1](T36-chiu-tai-khi-ca-lop-nop.md) | Đo tải khi cả lớp nộp cùng lúc | 1 · Chấm bài (máy chủ) | FR-140 | `(system design SD-06)` · — | T23-2, T28-1 | 1 |  | Đo ở máy xong (40 em: p95 55 ms), chờ đo trên Azure |
| [T26-5](T26-vong-sua-goi-y-ba-bac-to-cum-tu.md) | Giao diện vòng sửa | 2 · App học sinh | FR-065 | `add-revise-loop` · 5, 6 | T23-3, T26-1, T26-2, T26-4 | 2,5 | 24/12 | Xong (còn ảnh chụp 390px) |
| [T34-2](T34-lam-quen-3-buoc-va-nhiem-vu-hom-nay.md) | Nhiệm vụ hôm nay | 2 · App học sinh | FR-102 | `add-daily-mission` · 3 | T34-1 | 2,5 |  | Xong, chờ merge |
| [T31-5](T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md) | Chữa đề, GV giao đề cho lớp | 2 · App học sinh | FR-074, FR-075 | `add-mock-exam` · 6, 7, 8 | T26-5, T31-2, T31-4, T27-2 | 3 |  | Xong, chờ merge |
| [T27-2](T27-tai-khoan-giao-vien-dang-nhap-google-vao-lop-bang-link.md) | Nhiều lớp, phân quyền, xoá HS | 3 · App giáo viên | FR-041, FR-043 | `add-teacher-accounts` · 4, 6 | T27-1 | 3,5 |  | Xong, chờ merge |
| [T27-3](T27-tai-khoan-giao-vien-dang-nhap-google-vao-lop-bang-link.md) | Vào lớp bằng link hoặc QR | 3 · App giáo viên | FR-042 | `add-teacher-accounts` · 5 | T27-2 | 1,5 |  | Xong, chờ merge (còn quét QR bằng điện thoại) |
| [T32-1](T32-giao-vien-nhap-van-ban-rieng-ai-soan-cau-duyet-giao.md) | Văn bản riêng của GV, soạn nháp | 3 · App giáo viên | FR-080, FR-081 | `add-teacher-import` · 1, 2, 3 | T27-2 | 4,5 |  | Xong, chờ merge |
| [T32-2](T32-giao-vien-nhap-van-ban-rieng-ai-soan-cau-duyet-giao.md) | Duyệt, giao bài, nhập PDF | 3 · App giáo viên | FR-083, FR-082 | `add-teacher-import` · 4, 5, 6 | T32-1 | 4 |  | Xong, chờ merge (còn thử AI soạn thật) |
| [T33-1](T33-bang-diem-ai-can-chu-y-giao-vien-sua-tung-y-xuat-csv.md) | GV sửa điểm từng ý | 3 · App giáo viên | FR-090, FR-092 | `add-class-grading-review` · 1, 2, 4 | T23-1, T27-2 | 5 |  | Xong, chờ merge |
| [T33-3](T33-bang-diem-ai-can-chu-y-giao-vien-sua-tung-y-xuat-csv.md) | Duyệt xong, xuất CSV | 3 · App giáo viên | FR-093, FR-094 | `add-class-grading-review` · 5, 6, 7 | T33-1 | 2,5 |  | Xong, chờ merge (còn mở CSV bằng Excel) |
| [T30-1](T30-bao-cao-phu-huynh-toi-thieu.md) | Tính báo cáo phụ huynh | 3 · App giáo viên | FR-110 | `add-parent-report` · 1 | T31-4, T33-1, T34-1 (viết trước được với dữ liệu mẫu) | 2,5 |  | Xong, chờ merge |
| [T30-2](T30-bao-cao-phu-huynh-toi-thieu.md) | Màn báo cáo phụ huynh | 3 · App giáo viên | FR-111, FR-112 | `add-parent-report` · 2, 3, 4 | T30-1 | 3,5 |  | Xong, chờ merge (còn giáo viên đọc thử) |
| [T25-3](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md) | Hiệu chỉnh độ khó | 4 · Nội dung | FR-031 | `add-content-pipeline` · 2 | T25-1 | 3 |  | Chưa làm |
| [T25-4](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md) | Lô 1: 30 bài truyện, thơ | 4 · Nội dung | FR-034 | `add-content-pipeline` · 5 | T25-2 | 5 |  | Đang làm: 6 bài nháp ở `content/drafts`, chờ duyệt |
| [T25-5](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md) | Lô 2: 30 bài nghị luận, thông tin | 4 · Nội dung | FR-035 | `add-content-pipeline` · 5 | T25-2 | 5 |  | Đang làm: 6 bài nháp ở `content/drafts`, chờ duyệt |
| [T31-3](T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md) | 2 đề Hà Nội 2026 | 4 · Nội dung | FR-071 | `add-mock-exam` · 2 | T31-1, T25-2 | 2 |  | Có 4 đề, chờ giáo viên duyệt |
| [T28-2](T28-trien-khai-demo-lop-mau-kich-ban-7-phut.md) | Lớp mẫu và kịch bản demo | 5 · Hạ tầng, pháp lý | FR-123, FR-124 | `deploy-demo` · 4, 5, 6 | Các ticket MVP khác | 4 |  | Lớp mẫu và kịch bản xong, chờ dựng bản demo |

### Thử nghiệm (18 ngày công)

| Ticket | Việc | Luồng | Feature | Change · nhóm task | Phụ thuộc | Ngày công | Ai làm | Trạng thái |
|---|---|---|---|---|---|---|---|---|
| [T36-2](T36-chiu-tai-khi-ca-lop-nop.md) | Hàng đợi chấm (nếu T36-1 vượt 5%) | 1 · Chấm bài (máy chủ) | FR-141 | `(system design SD-06)` · — | T36-1 | 3 |  | Chưa làm |
| [T34-3](T34-lam-quen-3-buoc-va-nhiem-vu-hom-nay.md) | Mục tiêu và tổng kết tuần | 2 · App học sinh | FR-103 | `add-daily-mission` · 4, 5 | T34-2 | 2 |  | Xong, chờ merge |
| [T29-2](T29-chuan-bi-thu-nghiem-dong-y-ph-chi-so-dat-truoc.md) | Đồng ý phụ huynh, rút và xoá | 5 · Hạ tầng, pháp lý | FR-131, FR-132 | `prepare-pilot` · 2, 3 | T29-1, T27-2 | 5 |  | Xong, chờ merge |
| [T29-3](T29-chuan-bi-thu-nghiem-dong-y-ph-chi-so-dat-truoc.md) | Ghi danh, sự kiện ẩn danh, thống kê | 5 · Hạ tầng, pháp lý | FR-133, FR-134 | `prepare-pilot` · 4, 5, 6 | T29-2, T31-3 | 5 |  | Xong, chờ merge |
| [T29-4](T29-chuan-bi-thu-nghiem-dong-y-ph-chi-so-dat-truoc.md) | Trang đặt trước, bản thử nghiệm | 5 · Hạ tầng, pháp lý | FR-135, FR-136 | `prepare-pilot` · 7, 8, 9 | T30-2, T28-1 | 3 |  | Trang hỏi giá xong, chờ dựng bản thử nghiệm |

### Kho đề thật (Phase 1, mở 23/12/2026)

Hướng mới: ngữ liệu đề Ngữ văn ngoài SGK từ 2025, nên gom đề thật đã công bố thành kho có nguồn để luyện, rồi Phase 2 cho AI tạo đề tương đương. MVP 1 tháng: Đọc hiểu lớp 9, đề vào 10 năm 2025–2026. Chi tiết: [T38](T38-kho-de-that-co-nguon.md), change `add-exam-bank`.

| Ticket | Việc | Phụ thuộc | Ai làm | Trạng thái |
|---|---|---|---|---|
| [T38-1](T38-kho-de-that-co-nguon.md) | Danh mục 2025–2026, bảng dạng câu hỏi, chuẩn hoá toàn văn | — | Agent | Xong (101 đề JSON, 510 câu; mức/dạng chờ GV xác nhận) |
| [T38-2](T38-kho-de-that-co-nguon.md) | Lược đồ, nạp đề thật, cổng quyền sử dụng, API kho đề | T31, T23 | Agent | Xong · PR #23 |
| [T38-3](T38-kho-de-that-co-nguon.md) | Web: kho đề, làm đề thật, nhãn đáp án | T38-2 | Agent | Xong · PR #22 |
| [T38-4](T38-kho-de-that-co-nguon.md) | Web: luyện theo dạng, dạng hay mất điểm | T38-2 | Agent | Xong · PR #22 |
| [T38-5](T38-kho-de-that-co-nguon.md) | Xác nhận quyền sử dụng ngữ liệu, duyệt dạng và barem | T38-1 | Người | Chưa làm |

Bắt đầu một ticket bằng `/openspec-apply-change <tên change>` và chỉ làm các nhóm task ghi ở ticket đó.

T19 (trò chơi hoá) chỉ còn huy hiệu và chuỗi ngày; mục tiêu tuần đã chuyển vào T34. P1/P2 chưa mở change: học khi mất mạng, mã khôi phục, nhập đề từ ảnh (T16), trung tâm nhiều lớp, chấm phần Viết, AI trên máy.
