# Design

## Context

- T31 (`add-mock-exam`) đã có `exam_templates` (cấu trúc theo tỉnh/năm), `exams`, `exam_passages`, `questions.exam_id/exam_part`; đường `GET /api/exams`, `POST /api/exams/:id/submit`; trang `ExamList`, `Exam` có đồng hồ. Văn bản và câu của đề bị ẩn khỏi bài luyện thường và xếp mức.
- `passages.license` chỉ nhận `public-domain | original | permission`; `questions.origin` nhận `seed | ai | teacher`.
- Repo công khai. Quy tắc dự án: ngữ liệu chỉ gồm văn bản hết bảo hộ, nhóm tự viết hoặc được phép dùng. Đề thật có nhiều tác phẩm còn bảo hộ (ví dụ thơ Thanh Thảo, đề Hà Nội 2026).
- Hai agent đã lập danh mục đề vào 10 năm 2025 (63 tỉnh) và 2026 (34 tỉnh) vào `content/exams/catalog/*.csv`, toàn văn vào `corpus/private/exams/<năm>/`.

## Goals / Non-Goals

**Goals:**
- Một đề thật = một đề T31 có thêm thông tin nguồn; dùng lại nguyên đường làm đề, chấm theo thang, khoá điểm, chữa bài.
- Thông tin nguồn đủ để học sinh và giáo viên biết đề lấy từ đâu, năm nào, đáp án chính thức hay tham khảo.
- Không đưa toàn văn còn bảo hộ lên repo công khai; không hiện toàn văn chưa rõ quyền trong ứng dụng.
- Dạng câu hỏi là dữ liệu dùng chung cho kho đề, luyện theo dạng, thống kê dạng hay sai và AI tạo câu ở Phase 2.

**Non-Goals:**
- AI sinh câu/đề (Phase 2), chấm phần Viết, xuất Word/PDF cho giáo viên.
- Đề tốt nghiệp THPT, đề học sinh giỏi, đề giữa kỳ/cuối kỳ của trường: lược đồ nhận được, nhưng MVP chỉ nạp đề vào 10 năm 2025–2026.
- Kết luận pháp lý về trích dẫn: change này chỉ cung cấp trạng thái và cổng; người có thẩm quyền quyết định.

## Decisions

### 1. Đề thật là đề T31 có nguồn
Thêm cột vào `exams` thay vì bảng mới:
`exam_kind` (`vao_10 | tot_nghiep_thpt | giua_ky | cuoi_ky | hsg | luyen_tap`), `exam_source` (`chinh_thuc | minh_hoa | tham_khao | thi_thu | ai_tao`), `exam_year`, `region` (địa phương lúc thi, ví dụ "Hà Nội", "Bình Dương" năm 2025 trước sáp nhập), `issuer` (Sở GD&ĐT…, Bộ GD&ĐT, trường), `grade`, `source_url`, `cross_check_url`, `verification` (`da_doi_chieu | mot_nguon`), `answer_source` (`chinh_thuc | tham_khao | ai_soan_da_duyet`), `answer_url`, `notes`. Đề AI tạo ở Phase 2 dùng `exam_source = ai_tao`, nên nhãn "Đề do AI tạo" có chỗ từ đầu.

Mỗi đề thật có một mẫu (`exam_templates`) theo đúng cấu trúc của chính đề (số văn bản, số câu, điểm). Các đề cùng tỉnh, năm dùng chung mẫu.

### 2. Quyền sử dụng ngữ liệu và cổng hiển thị
`passages.license` thêm hai giá trị:
- `educational-quote`: trích dẫn để giảng dạy, có ghi tác giả và nguồn, **chỉ đặt được khi người được giao xác nhận** (ghi tên và ngày vào `license_note`);
- `unverified`: chưa rõ quyền (mặc định khi nạp đề thật).

Quy tắc: mọi đường trả toàn văn (`/api/exams/:id`, luyện theo dạng, tài liệu xuất) MUST bỏ đề hay câu có văn bản `unverified`. Danh sách kho đề vẫn trả đề đó dưới dạng **thẻ thông tin** (năm, địa phương, tác phẩm, tác giả, nguồn, link gốc) với `co_the_lam = false`. Bản trên mạng hiện chỉ đề `co_the_lam = true`; chưa ai xác nhận quyền thì kho đề chỉ có thẻ thông tin.

### 3. Toàn văn ngoài repo công khai
- Danh mục `content/exams/catalog/<năm>.csv` công khai: chỉ thông tin và link.
- Tệp đề chuẩn hoá `corpus/private/exams/<năm>/<mã>.json` (gitignore): ngữ liệu, câu hỏi, hướng dẫn chấm. `seed` đọc thư mục này và ghi vào cơ sở dữ liệu; triển khai lên mạng chạy `seed` từ máy người có tệp (như đã làm với Neon).
- Mã đề: `<ky-thi>-<dia-phuong-khong-dau>-<nam>-<loai>`, ví dụ `vao-10-ha-noi-2026-chinh-thuc`.

### 4. Tệp đề chuẩn hoá
```json
{
  "ma": "vao-10-ha-noi-2026-chinh-thuc",
  "ky_thi": "vao_10", "loai": "chinh_thuc", "nam": 2026, "dia_phuong": "Hà Nội",
  "don_vi": "Sở GD&ĐT Hà Nội", "khoi": 9,
  "nguon_url": "...", "doi_chieu_url": "...", "xac_minh": "da_doi_chieu",
  "dap_an": {"loai": "tham_khao", "url": "...", "ghi_chu": "Đáp án gợi ý của ..."},
  "mau": "ha-noi-2026",
  "van_ban": [{"so": 1, "ten": "Trăng trong rừng và những đứa trẻ", "tac_gia": "Thanh Thảo",
               "nam_sang_tac": null, "xuat_xu": "(…)", "the_loai": "tho", "chu_de": ["tuổi thơ", "thiên nhiên"],
               "quyen": "unverified", "noi_dung": "…"}],
  "cau": [{"so": 1, "van_ban": 1, "diem": 0.5, "muc": "nhan_biet", "dang": "the_tho",
           "de_bai": "…", "huong_dan_cham": ["Ý 1 …"], "can_cu": ["trích dẫn ngắn trong văn bản"]}],
  "phan_viet": "Tóm tắt đề phần Viết"
}
```
`huong_dan_cham` chuyển thành rubric từng ý (T23) với `answer_source` của đề; `can_cu` là trích dẫn neo căn cứ như ngữ liệu thường. Câu thiếu hướng dẫn chấm được AI soạn nháp (`draft-content`) và để `draft` tới khi giáo viên duyệt; đề chỉ mở khi đủ câu đã duyệt (quy tắc T31).

### 5. Bảng dạng câu hỏi
`content/taxonomy/question-types.json`: mã, tên, mô tả, mức thường gặp, thể loại áp dụng. Bản đầu (chỉnh sau khi gắn nhãn 2 năm đề):

| Mã | Tên |
|---|---|
| `the_loai_the_tho` | Thể loại, thể thơ, đặc điểm hình thức |
| `phuong_thuc_bieu_dat` | Phương thức biểu đạt |
| `ngoi_ke_diem_nhin` | Ngôi kể, điểm nhìn, người kể chuyện |
| `chi_tiet_hinh_anh` | Chi tiết, hình ảnh, từ ngữ được nhắc trong văn bản |
| `nghia_tu_cau` | Nghĩa của từ, câu, hình ảnh trong ngữ cảnh |
| `bien_phap_tu_tu` | Biện pháp tu từ và tác dụng |
| `noi_dung_chu_de` | Nội dung chính, chủ đề, nhan đề |
| `cam_xuc_thai_do` | Cảm xúc, tâm trạng, thái độ của nhân vật hoặc tác giả |
| `luan_de_luan_diem` | Luận đề, luận điểm, lí lẽ, bằng chứng (nghị luận) |
| `thong_tin_trinh_bay` | Cách trình bày thông tin, phương tiện phi ngôn ngữ (thông tin) |
| `tieng_viet` | Kiến thức tiếng Việt: từ loại, câu, liên kết, dẫn trực tiếp/gián tiếp |
| `thong_diep_bai_hoc` | Thông điệp, bài học rút ra |
| `lien_he_ban_than` | Liên hệ bản thân, nêu ý kiến đồng tình/không đồng tình |

Mỗi câu MUST có đúng một `dang` có trong bảng; `seed --check` báo mã lạ. Gắn dạng: agent gợi ý, giáo viên xác nhận khi duyệt câu.

### 6. Luyện theo dạng câu hỏi
`GET /api/exam-bank/questions?dang=bien_phap_tu_tu&the_loai=tho&limit=10`: trả các câu đã duyệt của đề `co_the_lam`, mỗi câu kèm văn bản của nó (không rubric, đáp án, căn cứ), thứ tự ngẫu nhiên có hạt giống theo ngày. Chấm từng câu bằng `POST /api/exam-bank/questions/:id/grade`: dùng hàm chấm T23, điểm theo thang của câu trong đề gốc, không ghi bài làm tự luyện lên máy chủ. Hết câu thật thì trả `het_cau_that = true` (Phase 2 nối AI tạo câu tương đương vào chỗ này).

### 7. Lịch sử và thống kê dạng hay sai trên máy
Lưu trong tiến độ trên máy (như T13/T34): mỗi lần làm đề hoặc câu theo dạng ghi `{ma_de|cau_id, dang, diem, toi_da, ngay}`. Trang Tiến độ thêm bảng "Dạng hay mất điểm": tỉ lệ điểm theo dạng, chỉ xét dạng có ≥ 3 câu đã làm, sắp từ thấp lên; mỗi dòng có nút "Luyện dạng này".

### 8. Nhãn hiển thị
- Đề: "Đề chính thức · Vào 10 · Hà Nội 2026 · Sở GD&ĐT Hà Nội", link "Xem đề gốc".
- Đáp án: "Hướng dẫn chấm chính thức" / "Đáp án tham khảo (nguồn: …)" / "Barem do AI soạn, giáo viên đã duyệt".
- Ngữ liệu: tác giả, dòng xuất xứ như in trong đề.
- Đề/câu AI tạo (Phase 2): "Do AI tạo, giáo viên đã duyệt", không bao giờ mang nhãn chính thức.

## Risks / Trade-offs

- **Quyền sử dụng chưa có người xác nhận** → kho đề trên mạng chỉ có thẻ thông tin. Giảm thiểu: bản chạy ở máy (thử nghiệm nội bộ) được bật `READCLUE_EXAM_BANK_PREVIEW=1` để xem toàn văn `unverified`, mặc định tắt; bản trên mạng không đặt biến này.
- **Đáp án tham khảo sai** → luôn ghi nhãn và nguồn; giáo viên duyệt barem trước khi đề mở (quy tắc T31).
- **Danh mục thiếu tỉnh, link chết** → giữ `verification`, `cross_check_url`; đề `chua_tim_thay` không nạp.
- **Gắn dạng không nhất quán** → bảng dạng cố định, `--check` chặn mã lạ, giáo viên xác nhận khi duyệt.

## Migration Plan

`0006_exam_bank.sql`: thêm cột `exams` (mặc định `exam_source='tham_khao'` cho đề T31 hiện có), mở rộng CHECK của `passages.license` và `questions.origin`, thêm `questions.question_type text`, `questions.answer_source text`, `passages.work_year smallint`, `passages.topics text[]`. Không xoá cột cũ; quay lui bằng cách bỏ cột mới.
