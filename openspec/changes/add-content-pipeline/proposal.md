# Proposal

## Why

Kho hiện có 9 bài, 45 câu (2 bài nằm trong SGK). Độ khó tính bằng công thức đoán với danh sách 317 âm tiết tự liệt kê, nên bài xếp mức chỉ có 9 câu và kết quả gần như vô nghĩa. Demo tuần 3 cần **60 bài (15 mỗi thể loại), 300 câu đã duyệt** và đề thi thử (T31) cần văn bản cùng câu hỏi đúng cấu trúc đề vào 10. Soạn tay không kịp: cần một dây chuyền AI soạn nháp, giáo viên duyệt, và độ khó được hiệu chỉnh với dữ liệu có nhãn (roadmap B1, B2, B3; UC-01, UC-03, UC-05).

## What Changes

- **Nguồn hợp lệ (B1).** Mỗi văn bản ghi rõ nguồn và căn cứ giấy phép; văn bản hết bảo hộ phải có tác giả trong danh sách nguồn hợp lệ (T02, việc của người) kèm năm mất. Văn bản có trong SGK được đánh dấu và không tính vào mục tiêu 60 bài.
- **Lệnh `draft-content` (B2).** Từ một tệp văn bản, gọi mô hình qua llm-gateway (đi qua PII Shield) soạn đúng 5 câu theo cấu trúc đề: 2 nhận biết trắc nghiệm, 1 thông hiểu trắc nghiệm, 1 thông hiểu trả lời ngắn, 1 vận dụng trả lời ngắn 5–7 dòng; kèm rubric từng ý, căn cứ và giải thích từng phương án. Kết quả là tệp JSON đúng định dạng `content/seed/`, qua cùng bước kiểm của lệnh nạp, và **luôn nạp ở trạng thái nháp** để duyệt trên `/duyet`.
- **Giữ câu đã duyệt trong repo.** Câu hỏi soạn bằng dây chuyền mang mã cố định; lệnh nạp không ghi đè câu người duyệt đã sửa; lệnh xuất ghi câu đã duyệt từ kho về tệp, để bản triển khai (T28) nạp lại được 300 câu đã duyệt.
- **Hiệu chỉnh độ khó (B3).** Thay danh sách âm tiết thông dụng bằng bảng tần suất âm tiết từ kho tiếng Việt mở; khớp hệ số bằng hồi quy tuyến tính theo nhãn lớp (ViMMRC 2.0 + bài của ta). Ngưỡng nhận: tương quan hạng giữa mức tính ra và lớp ≥ 0,6 trên tập kiểm giữ riêng.
- **Báo cáo độ phủ.** Chế độ kiểm in số bài theo thể loại × lớp, số câu đã duyệt và số câu xếp mức ở mỗi mức 2–9 (cần ≥ 3), để theo dõi mục tiêu 60 bài/300 câu.
- Không thêm migration. Giải thích từng phương án ghi vào cột do T23 thêm ở migration `0002`.

## Capabilities

### New Capabilities

- `content/question-drafting`: dây chuyền soạn nháp câu hỏi ngoài giao diện: từ tệp văn bản sinh 5 câu đúng cấu trúc đề vào 10 kèm rubric, căn cứ, giải thích phương án; kiểm như lệnh nạp; luôn vào hàng chờ duyệt.

### Modified Capabilities

- `content/corpus`: độ khó chuyển từ công thức tạm sang mô hình đã hiệu chỉnh có ngưỡng tương quan hạng; thêm yêu cầu ghi nguồn và căn cứ giấy phép, giữ câu đã duyệt khi nạp lại và xuất về tệp, báo cáo độ phủ kho (mục tiêu 60 bài/300 câu, ≥ 3 câu xếp mức mỗi mức 2–9).

## Impact

- Máy chủ: `server/crates/readclue-server/src/{text.rs,content.rs}`, `bin/seed.rs`; bin mới `draft-content`, `calibrate-difficulty`; tệp dữ liệu mới `syllable_freq.tsv`, `difficulty_model.json` thay `common_syllables.txt`.
- llm-gateway: lời nhắc `Task::DraftQuestions` trong `local_model.rs` (thêm giải thích phương án, trọng số ý). Tệp này T23 cũng sửa: cần thống nhất thứ tự merge.
- Nội dung: `content/sources.json` (danh sách nguồn hợp lệ từ T02), `content/drafts/`, `content/seed/` lên 60 bài, `content/eval/difficulty.csv` (chỉ số đặc trưng và nhãn, không chứa văn bản có bản quyền).
- Mức đọc của mọi văn bản được tính lại; tiến độ trên máy học sinh không phải chuyển đổi.
- Phụ thuộc: T02 (người) cho danh sách nguồn; cột giải thích phương án từ T23 (`0002`). T31 dùng `draft-content` và văn bản của change này.
