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

## Đợt feature theo OpenSpec (xem `docs/roadmap.md`)

Thứ tự làm theo đợt: trong một đợt các luồng chạy song song; sang đợt sau khi phụ thuộc đã merge. Mỗi ticket là một change trong `openspec/changes/` (proposal, spec, design, tasks) và một PR. Bắt đầu một change bằng `/openspec-apply-change <tên>`. Tiêu chí thành công của từng ticket nằm ở [`docs/features.md`](../docs/features.md) (F01–F13).

| Đợt | Ticket | Việc | Ai làm | Phụ thuộc | Change OpenSpec | Trạng thái |
|---|---|---|---|---|---|---|
| 0 | T22 | Test cho hành vi nền rồi archive | Agent | — | [`add-baseline-specs`](../openspec/changes/add-baseline-specs/) | Chưa làm |
| 1 | [T23](T23-cham-tung-y-rubric-bang-gemini.md) | Chấm từng ý rubric bằng Gemini, giải thích phương án sai, trần chi phí | Agent | T22 | [`add-rubric-item-grading`](../openspec/changes/add-rubric-item-grading/) | Chưa làm |
| 1 | [T24](T24-bo-do-chat-luong-cham.md) | Bộ đo chất lượng chấm (≥ 80 bài có nhãn GV), lệnh `eval-grading` | Cả hai | — (chạy với T23) | [`add-grading-eval`](../openspec/changes/add-grading-eval/) | Chưa làm |
| 1 | [T25](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md) | Dây chuyền nội dung: `draft-content`, hiệu chỉnh độ khó, 60 bài/300 câu | Cả hai | T02; T23 trước khi merge | [`add-content-pipeline`](../openspec/changes/add-content-pipeline/) | Chưa làm |
| 1 | [T27](T27-tai-khoan-giao-vien-dang-nhap-google-vao-lop-bang-link.md) | Tài khoản GV (Google), nhiều lớp, vào lớp bằng link/QR, xoá HS | Agent | T22 | [`add-teacher-accounts`](../openspec/changes/add-teacher-accounts/) | Chưa làm |
| 2 | [T26](T26-vong-sua-goi-y-ba-bac-to-cum-tu.md) | Vòng sửa: gợi ý 3 bậc, màn đọc mới, tô cụm từ, sửa một lần | Agent | T23 | [`add-revise-loop`](../openspec/changes/add-revise-loop/) | Chưa làm |
| 2 | [T31](T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md) | Đề thi thử Đọc hiểu vào 10 theo mẫu tỉnh | Agent | T23, T25; chữa bài chờ T26 | [`add-mock-exam`](../openspec/changes/add-mock-exam/) | Chưa làm |
| 2 | [T32](T32-giao-vien-nhap-van-ban-rieng-ai-soan-cau-duyet-giao.md) | GV nhập văn bản riêng → AI soạn câu → duyệt → giao | Agent | T27 | [`add-teacher-import`](../openspec/changes/add-teacher-import/) | Chưa làm |
| 2 | [T33](T33-bang-diem-ai-can-chu-y-giao-vien-sua-tung-y-xuat-csv.md) | Bảng điểm "ai cần chú ý", GV sửa từng ý, xuất CSV | Agent | T23, T27 | [`add-class-grading-review`](../openspec/changes/add-class-grading-review/) | Chưa làm |
| 2 | [T34](T34-lam-quen-3-buoc-va-nhiem-vu-hom-nay.md) | Làm quen 3 bước, nhiệm vụ hôm nay theo điểm yếu (chỉ web) | Agent | T22 | [`add-daily-mission`](../openspec/changes/add-daily-mission/) | Chưa làm |
| 3 | [T30](T30-bao-cao-phu-huynh-toi-thieu.md) | Báo cáo PH tối thiểu do GV kiểm | Cả hai | T31, T33, T34 | [`add-parent-report`](../openspec/changes/add-parent-report/) | Chưa làm |
| 3 | [T28](T28-trien-khai-demo-lop-mau-kich-ban-7-phut.md) | Triển khai demo, lớp mẫu, kịch bản 7 phút | Cả hai | Đợt 1–2, T30 | [`deploy-demo`](../openspec/changes/deploy-demo/) | Chưa làm |
| 4 | [T29](T29-chuan-bi-thu-nghiem-dong-y-ph-chi-so-dat-truoc.md) | Đồng ý PH, sự kiện ẩn danh, 4 chỉ số, trang đặt trước 79.000đ | Cả hai | T28, T14 | [`prepare-pilot`](../openspec/changes/prepare-pilot/) | Chưa làm |

T19 (trò chơi hoá) chỉ còn huy hiệu và chuỗi ngày; mục tiêu tuần đã chuyển vào T34. P1 chưa mở change: học khi mất mạng, mã khôi phục, nhập đề từ ảnh (T16), trung tâm nhiều lớp.
