# Design

## Context

- T23 (`add-rubric-item-grading`) chốt đường chấm trả lời ngắn: `grading::rule_items`, `grading::merge_model` (gộp phán định mô hình với từ khoá theo từng ý, kiểm `trich`), `grading::rubric_sha`, lời nhắc `Task::Grade` và công tắc `READCLUE_AI_GRADING`. Xem `openspec/changes/add-rubric-item-grading/design.md` D1–D3, D8.
- Kho hiện có 9 văn bản, 18 câu trả lời ngắn, chỉ ở mức thông hiểu và vận dụng, chưa có câu trả lời ngắn mức nhận biết. Đề Hà Nội có câu tự luận nhận biết 0,5 điểm, nên bộ đo cần câu hỏi riêng.
- Repo công khai. `pii-shield` đã có bộ nhận dạng định danh tiếng Việt và cách dùng không gửi gì ra ngoài.
- Lệnh `seed --check` là mẫu cho một lệnh kiểm chạy không cần cơ sở dữ liệu.

## Goals / Non-Goals

**Goals:**
- Một lệnh tái lập được: cùng bộ đo, cùng mô hình thì ra cùng kết luận (trong giới hạn nhiệt độ mô hình).
- Bộ đo không phụ thuộc tiến độ nội dung của T25.
- Kiểm bộ đo trong CI mà không cần khoá mô hình.

**Non-Goals:**
- Tỉ lệ ý giáo viên sửa trong thử nghiệm (E2 phần D3): T33 làm, không thay độ khớp A5.
- Đo chất lượng câu hỏi AI soạn (T25) hay chấm phần Viết (P2).
- Giao diện gán nhãn trên web. Giáo viên gán nhãn trên bảng tính rồi xuất ra JSONL theo khuôn (D6).

## Decisions

### D1. Khuôn một dòng trong `content/eval/grading.jsonl`

```json
{"id": "thu-dieu-th-07",
 "nguon_cau_hoi": "seed",
 "van_ban": "thu-dieu", "cau": 3,
 "rubric_sha": "a1b2c3d4",
 "bai_lam": "Cảnh thu vắng lặng, chỉ có tiếng lá rơi",
 "nguon_bai": "gia_lap",
 "nhom": ["khong_dau"],
 "gv": {"y": [true, false], "nguoi_gan": "GV1", "ghi_chu": "thiếu chi tiết ngõ trúc"}}
```

- `nguon_cau_hoi`: `seed` (đọc `content/seed/<van_ban>.json`) hoặc `eval` (đọc `content/eval/questions/<van_ban>.json`, cùng định dạng seed). `cau` là vị trí câu hỏi trong tệp, đếm từ 0.
- `rubric_sha`: băm rubric lúc gán nhãn, dùng đúng `grading::rubric_sha` của T23.
- `nguon_bai`: `gia_lap` (giáo viên hoặc nhóm viết theo kiểu học sinh) hoặc `that_an_danh` (bài thật đã bỏ định danh, có đồng ý). Với `that_an_danh` phải có thêm `"dong_y": true`.
- `nhom`: tập con của `lac_de`, `khong_dau`, `chep_nguyen_van`. Mức (nhận biết, thông hiểu, vận dụng) lấy từ `skill` của câu hỏi, không ghi lại trong dòng.
- `gv.y`: một phán định cho mỗi ý rubric, theo đúng thứ tự. `gv.nguoi_gan`: mã dạng `GV<số>`. Giá trị `ai`, `model` hay rỗng đều bị loại.
- `id` duy nhất trong tệp, dùng trong báo cáo thay cho nội dung bài làm.

Phương án đã cân nhắc: (a) chép cả văn bản và rubric vào từng dòng để tự chứa. Cách này làm tệp phình to, và rubric trong bộ đo dễ lệch khỏi rubric học sinh thật được chấm. (b) Trỏ bằng UUID trong cơ sở dữ liệu. Cách này làm lệnh đo phụ thuộc cơ sở dữ liệu và không chạy được trong CI. Chọn trỏ theo `slug` + vị trí, có băm rubric để phát hiện lệch.

### D2. Câu hỏi riêng của bộ đo: `content/eval/questions/*.json`

Cùng định dạng `content/seed/`, qua cùng `content::check`, nên vẫn bị kiểm giấy phép (`public-domain`, `original`, `permission`) và neo căn cứ. Các tệp này **không** được `seed` nạp vào cơ sở dữ liệu, nên không đến tay học sinh. Dùng thư mục này để bổ sung câu trả lời ngắn mức nhận biết và câu kiểu đề Hà Nội. Khi T25 đưa câu tương tự vào kho, có thể chuyển dòng sang `nguon_cau_hoi: "seed"` và gán lại nhãn nếu rubric khác.

### D3. Cách tính

- Điểm giáo viên `d_gv = Σ trong_so(ý gv đạt) / Σ trong_so`; đạt khi `d_gv ≥ grading::PASS` (0,6).
- Điểm máy `d_may` là `ItemGrade.diem` trả về từ đúng chuỗi xử lý của máy chủ khi AI chấm bật: gọi `gateway.send(Task::Grade)` với lời nhắc của T23, rồi `merge_model`. Câu bỏ trống đi đường từ khoá như máy chủ.
- **Độ khớp** = số bài (không lỗi mô hình và `dat_gv == dat_may`) / số bài hợp lệ.
- **Sai số tuyệt đối trung bình** = trung bình `|d_gv − d_may|` trên các bài không lỗi mô hình. Báo kèm `n`.
- **Độ khớp từng ý** = số ý trùng phán định / tổng số ý của các bài không lỗi.
- **Lỗi mô hình**: lỗi gateway, quá 20 giây, hoặc `merge_model` trả `None`. Thử lại tối đa 2 lần, cách nhau 2 giây rồi 4 giây. Vẫn lỗi thì đếm vào `loi_mo_hinh` và tính là không khớp.
- Không dùng bộ nhớ tạm, trần ngày hay giới hạn người gửi của T23. Lệnh không mở cơ sở dữ liệu và gửi tuần tự từng bài, mỗi lần một lời gọi, để không chạm giới hạn tốc độ của Gemini.
- Kết luận ngưỡng: `do_khop ≥ 0,85 && sai_so ≤ 0,2` → `ĐẠT NGƯỠNG BẬT AI CHẤM (<tên mô hình>)`.

### D4. Lệnh `eval-grading` (`src/bin/eval_grading.rs`, logic trong `src/eval.rs`)

```
cargo run --bin eval-grading -- [--kiem | --chi-tu-khoa] [--tep content/eval/grading.jsonl] [--bao-cao <tệp.json>]
```

- Mặc định: kiểm bộ đo rồi chấm bằng mô hình. Đọc `READCLUE_LLM_URL/MODEL/API_KEY` như máy chủ (`gateway_from_env`). Thiếu cấu hình thì báo lỗi và thoát mã 2.
- `--kiem`: chỉ kiểm định dạng, tham chiếu câu hỏi, băm rubric, độ phủ, định danh cá nhân và `id` trùng. Không gọi mô hình. CI chạy chế độ này.
- `--chi-tu-khoa`: chấm bằng `rule_items`, in cùng bảng nhưng ghi "cách chấm: từ khoá" và không in kết luận ngưỡng.
- `--bao-cao`: ghi JSON gồm ngày giờ, tên mô hình, băm tệp bộ đo, các chỉ số tổng và theo nhóm, và danh sách bài lệch (chỉ `id`, `nhom`, `gv.y`, `may.y`, `cach_cham`). Không chép `bai_lam`, `trich` hay `nhan_xet`. Gợi ý lưu ở `content/eval/reports/<yyyy-mm-dd>-<mô hình>.json` và commit để làm bằng chứng cho công tắc.
- Mã thoát: `0` đạt ngưỡng (hoặc `--kiem` hợp lệ), `1` chưa đạt, `2` bộ đo hoặc cấu hình lỗi (thiếu bài, thiếu nhóm, thiếu cấu hình).
- Bản in ra màn hình có bảng tổng, bảng theo mức và nhóm, rồi tối đa 30 bài lệch. Màn hình được phép in `bai_lam` của bài lệch để người đọc tìm lỗi rubric, vì bộ đo vốn đã công khai.

### D5. Kiểm định danh cá nhân

Dùng `pii_shield::PiiShield::mask` trên `bai_lam` và `gv.ghi_chu` của mỗi dòng trong một `ShieldSession` cục bộ. Có bất kỳ chỗ giữ nào thì loại dòng với lỗi "định danh cá nhân", nêu loại định danh và số dòng, không in lại giá trị. Không có lời gọi mạng nào nên `no_bypass.rs` không đổi. Tên nhân vật trong văn bản (ví dụ "Lan" trong "Chiếc áo len") có thể bị nhận nhầm là họ tên. Khi đó người gán nhãn đổi cách viết hoặc thêm tên đó vào danh sách tên nhân vật được phép trong `content/eval/README.md`. Lệnh đọc danh sách này từ khoá `cho_phep_ten` của câu hỏi trong tệp `eval` hoặc trong một tệp `content/eval/ten-nhan-vat.txt`.

### D6. Quy trình gán nhãn (việc của người)

1. Agent sinh bản nháp bài làm giả lập theo từng nhóm và mức (`content/eval/nhap/*.csv`, không commit nhãn). Nháp **không** có phán định.
2. Giáo viên (ít nhất 1, tốt nhất 2 người, mã `GV1`, `GV2`) sửa bài làm cho giống học sinh thật, thêm bài thật đã ẩn danh nếu có đồng ý, rồi gán đạt/không đạt cho từng ý trên bảng tính.
3. Một tập lệnh nhỏ chuyển CSV thành JSONL và tính `rubric_sha`. Chạy `eval-grading --kiem` đến khi xanh.
4. Nếu hai giáo viên cùng chấm một bài mà phán định khác nhau, họ thống nhất trước khi đưa vào bộ đo. Ghi số bài phải thống nhất vào `content/eval/README.md` để biết mức đồng thuận giữa người với người.

Ước lượng: 80–100 bài × 2–3 phút mỗi bài là khoảng 3–4 giờ công giáo viên.

## Risks / Trade-offs

- [Bài giả lập dễ hơn bài thật nên độ khớp ảo] → yêu cầu nhóm lạc đề và chép nguyên văn. Khi có đồng ý ở đợt F, thay dần bằng bài thật ẩn danh và chạy lại.
- [Nhiệt độ mô hình làm kết quả dao động giữa các lần chạy] → chạy 2 lần trước khi bật. Kết luận đạt phải đúng ở cả hai lần. Ghi điều này vào `content/eval/README.md`. Nhiệt độ 0,3 do T23 đặt.
- [Ngưỡng 0,6 cho kết luận đạt/không đạt khác cách giáo viên nghĩ "đạt"] → giáo viên chỉ gán từng ý. Kết luận được suy ra bằng cùng quy tắc với học sinh, nên phép so là công bằng. Báo cáo kèm độ khớp từng ý để thấy lệch ở tầng ý.
- [Lớp che định danh nhận nhầm tên nhân vật] → danh sách tên được phép (D5).
- [Một giáo viên gán nhãn thì độ khớp phản ánh một người] → khuyến nghị 2 giáo viên và ghi mức đồng thuận. Đây là câu hỏi mở cho người dùng.
- [T23 chưa merge khi bắt đầu] → làm trước `--kiem` và `--chi-tu-khoa` (chỉ cần `rule_items`, `rubric_sha`). Đường mô hình làm sau khi T23 merge.

## Migration Plan

Không có migration. Thêm bước CI `eval-grading --kiem` sau bước `seed --check`, có điều kiện `if: hashFiles('content/eval/grading.jsonl') != ''`. Trong lúc giáo viên chưa gán đủ nhãn, tệp chưa được commit nên CI không đỏ. Lệnh không có ngoại lệ cho bộ đo nhỏ: dưới 80 bài thì luôn thoát mã 2.

## Open Questions

- Danh sách tên nhân vật được phép đặt trong từng tệp câu hỏi (`cho_phep_ten`) hay một tệp chung. Chốt khi gặp trường hợp đầu tiên, không đổi hành vi.
