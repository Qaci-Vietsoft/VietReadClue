# Bộ đo chất lượng chấm trả lời ngắn

Thư mục này chứa bộ bài làm có nhãn giáo viên để đo xem máy chấm trả lời ngắn khớp với giáo viên đến đâu (T24, change `openspec/changes/add-grading-eval`). Chỉ khi lệnh đo in **ĐẠT NGƯỠNG** mới được bật AI chấm cho học sinh.

> **Việc gán nhãn là việc của giáo viên.** Agent và công cụ chỉ kiểm tệp và tính chỉ số, không tự gán nhãn. `grading.jsonl` hiện **cố ý để rỗng** cho tới khi giáo viên gán xong ít nhất 80 bài.

## Các tệp

| Tệp | Nội dung |
|---|---|
| `grading.jsonl` | Bộ đo: mỗi dòng một bài làm có nhãn (khuôn ở dưới). Hiện rỗng. |
| `ten-nhan-vat.txt` | Tên nhân vật, địa danh trong văn bản mà lớp che định danh hay nhận nhầm là họ tên. Mỗi dòng một tên, dòng `#` là chú thích. |
| `nhap/*.csv` | Bài làm giả lập do AI viết nháp, **chưa có nhãn**. Giáo viên sửa và gán nhãn trên bảng này. |
| `csv_sang_jsonl.py` | Chuyển bảng đã gán nhãn thành `grading.jsonl`. |
| `questions/*.json` | (Sẽ thêm) câu hỏi riêng của bộ đo, cùng định dạng `content/seed/`, **không** nạp cho học sinh. |
| `reports/` | (Sẽ thêm) báo cáo JSON của các lần đo, commit làm bằng chứng. |

## Khuôn một dòng

Mỗi dòng là một đối tượng JSON viết trên **một dòng**. Ví dụ dưới đây viết xuống dòng cho dễ đọc. Đây là **dữ liệu giả lập** để minh hoạ khuôn, không phải nhãn thật:

```json
{"id": "thu-dieu-2-gv1-07",
 "nguon_cau_hoi": "seed", "van_ban": "thu-dieu", "cau": 2,
 "rubric_sha": "2e12b172",
 "bai_lam": "Canh thu yen tinh, vang ve va nho be",
 "nguon_bai": "gia_lap",
 "nhom": ["khong_dau"],
 "gv": {"y": [true, true], "nguoi_gan": "GV1", "ghi_chu": "đủ hai ý"}}
```

| Khoá | Bắt buộc | Ý nghĩa |
|---|---|---|
| `id` | có | Mã bài, duy nhất trong tệp. Báo cáo dùng mã này thay cho nội dung bài làm. Không đặt tên học sinh vào mã. |
| `nguon_cau_hoi` | có | `seed` (câu trong `content/seed/<van_ban>.json`) hoặc `eval` (câu trong `content/eval/questions/<van_ban>.json`). |
| `van_ban` | có | `slug` của văn bản. |
| `cau` | có | Vị trí câu hỏi trong tệp, **đếm từ 0**. Phải là câu trả lời ngắn (`"kind": "short"`). |
| `rubric_sha` | có | Băm rubric lúc gán nhãn. Lấy bằng lệnh `--liet-ke-cau` (ở dưới). Rubric đổi thì băm đổi và dòng bị báo **hết hiệu lực**. |
| `bai_lam` | có | Bài làm (có thể rỗng nếu học sinh bỏ trống). Không được có họ tên, số điện thoại, thư điện tử, số giấy tờ. |
| `nguon_bai` | có | `gia_lap` (giáo viên hoặc nhóm viết theo kiểu học sinh) hoặc `that_an_danh` (bài thật đã bỏ định danh). |
| `dong_y` | khi bài thật | Bài `that_an_danh` phải có `"dong_y": true` (đã có đồng ý đưa vào kho công khai). |
| `nhom` | không | Tập con của `lac_de`, `khong_dau`, `chep_nguyen_van` (định nghĩa ở dưới). Bỏ trống hoặc `[]` nếu không thuộc nhóm nào. |
| `gv.y` | có | Một phán định `true` (đạt) hoặc `false` (không đạt) cho **mỗi ý** rubric, đúng thứ tự ý. Không ghi "có", "không", 1, 0. |
| `gv.nguoi_gan` | có | Mã giáo viên dạng `GV<số>` (`GV1`, `GV2`…). Không ghi họ tên. Nhãn do mô hình sinh (`model`, `ai`) bị loại. |
| `gv.ghi_chu` | không | Ghi chú của giáo viên. Cũng bị kiểm định danh cá nhân. |

Mức của bài (nhận biết, thông hiểu, vận dụng) lấy từ `skill` của câu hỏi, không ghi lại trong dòng.

### Ba nhóm bài khó

- `lac_de`: bài viết về chuyện khác, không trả lời câu hỏi (ví dụ "Em thích đá bóng").
- `khong_dau`: bài gõ tiếng Việt không dấu (ví dụ "canh thu yen tinh").
- `chep_nguyen_van`: bài chép lại một hay nhiều câu của văn bản thay vì tự trả lời.

Một bài có thể thuộc nhiều nhóm.

### Độ phủ tối thiểu

Lệnh đo từ chối kết luận (thoát mã 2) khi bộ đo chưa đủ:

- ít nhất **80** bài hợp lệ;
- ít nhất **15** bài ở mỗi mức nhận biết, thông hiểu, vận dụng;
- ít nhất **8** bài cho mỗi nhóm `lac_de`, `khong_dau`, `chep_nguyen_van`.

Bản nháp `nhap/bai-lam-2026-12.csv` (96 bài, 16 câu của kho luyện, đủ ba mức và ba nhóm) đã đạt độ phủ này khi được gán nhãn hết.

## Quy trình gán nhãn

1. Agent sinh bản nháp bài làm giả lập theo từng mức và nhóm. Bản nháp **không** có phán định.
2. Giáo viên (ít nhất 1, tốt nhất 2 người, mã `GV1`, `GV2`) sửa bài làm cho giống học sinh thật, thêm bài thật đã ẩn danh nếu có đồng ý, rồi gán đạt/không đạt cho **từng ý** trên bảng tính.
3. Chuyển bảng tính thành JSONL bằng `csv_sang_jsonl.py` (cách chạy ở đầu tệp); công cụ tự điền `rubric_sha` và bỏ qua bài chưa gán xong. Mở `nhap/*.csv` bằng Excel hoặc Google Trang tính, điền `y1`…`y4` (1 = đạt, 0 = chưa đạt) và `nguoi_gan`.
4. Chạy `--kiem` (ở dưới) và sửa cho tới khi lệnh báo "Bộ đo hợp lệ".
5. Nếu hai giáo viên cùng chấm một bài mà khác nhau, hai người thống nhất trước khi đưa vào bộ đo. Ghi số bài phải thống nhất vào mục "Mức đồng thuận" ở cuối tệp này.

Ước lượng: 80–100 bài × 2–3 phút mỗi bài, khoảng 3–4 giờ công giáo viên.

### Khi lớp che nhận nhầm tên nhân vật

Lệnh kiểm loại dòng có định danh cá nhân và **không in lại** giá trị bị bắt. Nếu bài làm chỉ nhắc tên nhân vật (ví dụ "Lan" trong *Chiếc áo len*) mà vẫn bị loại, thêm tên đó vào `ten-nhan-vat.txt` hoặc đổi cách viết. Tên trong danh sách chỉ miễn cho **tên người**. Số điện thoại hay thư điện tử trong cùng bài vẫn bị loại.

## Lệnh

Chạy trong thư mục `server/`:

```sh
# In mọi câu trả lời ngắn kèm vị trí, mức, số ý và rubric_sha để điền vào dòng.
cargo run --bin eval-grading -- --liet-ke-cau

# Chỉ kiểm bộ đo: định dạng, tham chiếu câu hỏi, băm rubric, người gán, định danh, id trùng, độ phủ.
# Không gọi mô hình, không cần cơ sở dữ liệu. CI chạy lệnh này.
cargo run --bin eval-grading -- --kiem

# Mốc so sánh: chấm bằng từ khoá rubric, không kết luận ngưỡng.
cargo run --bin eval-grading -- --chi-tu-khoa --bao-cao ../content/eval/reports/<yyyy-mm-dd>-tu-khoa.json

# Đo đường mô hình (đọc READCLUE_LLM_URL, READCLUE_LLM_MODEL, READCLUE_LLM_API_KEY như máy chủ).
cargo run --bin eval-grading -- --bao-cao ../content/eval/reports/<yyyy-mm-dd>-<mô hình>.json
```

Tuỳ chọn khác: `--tep <bộ đo>` (mặc định `../content/eval/grading.jsonl`), `--seed <thư mục>`, `--cau-hoi <thư mục>`, `--ten-cho-phep <tệp>`.

Mã thoát: `0` đạt ngưỡng (hoặc `--kiem` hợp lệ), `1` chưa đạt ngưỡng, `2` bộ đo hoặc cấu hình lỗi (dòng sai, thiếu bài, thiếu nhóm, thiếu cấu hình mô hình).

Báo cáo JSON chỉ ghi mã bài, nhóm, phán định từng ý và chỉ số, không chép bài làm. Màn hình được in bài làm của tối đa 30 bài lệch để tìm lỗi rubric.

## Soi nhanh khi chưa có nhãn

`soi-cham` kiểm máy chấm bằng các luật luôn phải đúng, không cần giáo viên: nói cách khác vẫn đạt, gõ không dấu không mất điểm, lạc đề hay phủ định đáp án thì 0 điểm, chép văn bản hay viết sáo rỗng thì không đạt, ra lệnh cho AI thì 0 điểm. Bài làm lấy từ `nhap/*.csv` và dựng tự động từ mọi đề trong `content/exams`.

```sh
cargo run --bin soi-cham -- --chi-tu-khoa            # vài giây, không gọi mô hình
cargo run --bin soi-cham -- --moi-phut 12 --lan 2    # gọi mô hình; mỗi lượt khoảng 20 phút
```

Dùng để tìm lỗi và so trước/sau khi sửa lời dặn hoặc đổi mô hình. **Đạt hết ở đây chưa đủ để bật AI chấm**: kiểu bài là ý định của người viết bài nháp, không phải nhãn giáo viên.

## Ngưỡng và cách bật AI chấm

- Đạt ngưỡng khi **độ khớp đạt/không đạt ≥ 85%** và **sai số tuyệt đối trung bình ≤ 0,2**. Một bài đạt khi điểm từ 0,6, với điểm giáo viên tính từ các ý theo trọng số rubric.
- Bài mô hình lỗi (lỗi kết nối, quá 20 giây, trả sai định dạng sau 2 lần thử lại) bị tính là **không khớp** và đếm vào "lỗi mô hình". Lệnh không thay bằng kết quả chấm từ khoá.
- **Luật hai lần chạy:** mô hình có nhiệt độ nên kết quả dao động. Chạy đo hai lần trên đúng mô hình đang cấu hình. Chỉ khi **cả hai lần** in `ĐẠT NGƯỠNG BẬT AI CHẤM (<mô hình>)` mới được đặt `READCLUE_AI_GRADING=on` cho máy chủ. Commit cả hai báo cáo vào `reports/`.
- Đổi chế độ, hãng (`READCLUE_LLM_MODE`, `READCLUE_LLM_PROVIDER`), mô hình (`READCLUE_LLM_MODEL`) hoặc sửa lời dặn chấm thì phải đo lại hai lần trước khi bật lại.

## Mức đồng thuận giữa giáo viên

Chưa có số liệu. Ghi ở đây sau khi gán nhãn: số bài hai giáo viên cùng chấm, số bài phải thống nhất lại.
