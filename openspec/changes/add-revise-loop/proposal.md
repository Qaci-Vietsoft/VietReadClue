# Proposal

## Why

Bài luyện hiện nay hiện văn bản và câu hỏi cùng lúc, chỉ cho tô cả câu, và hiện đáp án ngay khi học sinh làm sai. Như vậy học sinh không có lý do tự sửa. UC-02 là lõi của vòng học: học sinh thiếu ý thì xem ý nào còn thiếu, lần lượt mở ba bậc gợi ý, tô dẫn chứng, sửa một lần rồi so hai điểm. Đây cũng là phần dài nhất của kịch bản demo (3 phút) và là nguồn số liệu "số câu sửa đúng / số câu thiếu ý lần đầu". T23 đã chốt kết quả chấm từng ý `cham_y`, nên vòng sửa dựng được ngay trên đó.

## What Changes

- **Màn đọc mới (C2):** đọc trước, câu hỏi chỉ hiện sau khi bấm "Đã đọc xong". Trên điện thoại, câu hỏi nằm trong ngăn kéo từ dưới lên, văn bản luôn nhìn thấy.
- **Tô theo cụm từ (C2):** học sinh tô đoạn bất kỳ. Mỗi cụm lưu số câu, vị trí ký tự trong câu và trích dẫn. Máy chủ quy cụm về câu để kiểm căn cứ, so khớp trích dẫn không phân biệt dấu. Bàn phím vẫn tô được cả câu.
- **Vòng sửa (C3), BREAKING với API chấm:** câu chưa đúng ở lần nộp đầu không còn kèm đáp án, giải thích hay căn cứ đúng. Học sinh thấy danh sách ý đã nêu / còn thiếu (`cham_y` của T23) và được sửa đúng một lần, hoặc bỏ sửa để xem đáp án. Điểm lần đầu bị khoá.
- **Gợi ý 3 bậc (A3):** endpoint `POST /api/questions/:id/hint`. Bậc 1 chỉ đoạn cần đọc lại, bậc 2 đặt một câu hỏi gợi mở dựa trên bản nháp (mô hình qua gateway, có lọc lộ đáp án), bậc 3 tô câu căn cứ. Không bậc nào đưa đáp án. Gợi ý chỉ mở sau lần nộp đầu.
- **Lần làm:** máy chủ trả một mã lần làm có chữ ký sau lần nộp đầu, mang điểm lần đầu đã khoá. Sửa, bỏ sửa và gợi ý đều cần mã này, nên đáp án không lộ trước khi nộp mà máy chủ vẫn không phải lưu gì cho học sinh tự luyện.
- Lưu cho bài giao (migration `0004`): cụm từ đã tô, điểm và bài làm lần sửa, thời điểm sửa hoặc bỏ sửa, bậc gợi ý cao nhất đã dùng. Cột `score` hiện có vẫn là điểm lần đầu.
- Bỏ nút "Làm lại bài này" sau khi chốt. Luyện lại đi qua hàng ôn.
- **Ngoài phạm vi:** học khi mất mạng (C5, P1), nhiệm vụ hằng ngày (C4, T34), đề thi thử (T31).

## Capabilities

### New Capabilities
- `practice/hints`: gợi ý ba bậc theo thứ tự cho câu chưa đúng ở lần nộp đầu, không bậc nào đưa đáp án; gọi mô hình qua gateway và có đường dự phòng.
- `practice/revision`: lần làm có điểm lần đầu khoá và tối đa một lần sửa mỗi câu; đáp án chỉ hiện sau khi sửa hoặc bỏ sửa; ghi điểm hai lần cho bài giao.

### Modified Capabilities
- `practice/practice-session`: đọc trước rồi mới hiện câu hỏi; bố cục điện thoại; tô theo cụm từ thay cho cả câu; quy cụm từ về câu khi chấm; kết quả lần đầu không lộ đáp án của câu chưa chốt.

## Impact

- Máy chủ: `routes/practice.rs` (chấm lần đầu, mới `revise`, `reveal`), mới `routes/hints.rs`, `routes/mod.rs` (đường mới), `text.rs` (mỏ neo cấp ký tự), mới `attempt.rs` (mã lần làm), `grading.rs` (lọc gợi ý). `llm-gateway/src/{sealed.rs, local_model.rs, fake.rs}`: thêm `Task::Hint`.
- Cơ sở dữ liệu: `server/migrations/0004_revision_and_highlights.sql`.
- API: `POST /api/passages/:id/grade` (đổi: câu chưa chốt không có đáp án; thêm `trang_thai`, `lan_lam`), mới `POST /api/passages/:id/revise`, `POST /api/passages/:id/reveal`, `POST /api/questions/:id/hint`. `AnswerIn` thêm `highlights`.
- Web: `pages/Practice.tsx`, `pages/Review.tsx`, `components/{PassageView,QuestionCard}.tsx`, mới `components/{HintPanel,BottomSheet,ItemChecklist}.tsx`, `api.ts`, `progress.ts` (thêm điểm lần sửa, không đổi cách tính mức).
- Cấu hình mới: `READCLUE_ATTEMPT_SECRET`.
- Các change khác cần biết: T31 dùng lại mã lần làm và quy tắc khoá điểm lần đầu; T33 đọc các cột lần sửa và `highlights`; T34 và T30 dùng điểm lần đầu; T23 cung cấp `cham_y`, trần chi phí và lọc từ khoá.
