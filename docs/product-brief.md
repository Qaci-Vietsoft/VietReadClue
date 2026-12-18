# ReadClue: phân tích đối thủ, danh sách tính năng, thứ tự ưu tiên

Dòng đề xuất "ReadClue – AI Reading Comprehension" (Academic Assistant, PIC Phạm Tuấn Anh) chuyển sang dựng app. Trước khi viết mã cần: danh sách tính năng, điểm mạnh/yếu của app hiện có, thứ tự làm, và lý do người dùng chọn ReadClue thay vì app khác.

Nghiên cứu ngày 18/12/2026 (3 agent: đối thủ quốc tế, bối cảnh Việt Nam, khả năng chạy AI offline). **[V]** = đã đọc ở nguồn, **[I]** = suy luận.

> **Việc còn thiếu:** mục "Nguồn" ở cuối chưa có URL. Các nguồn đã tra nằm trong kết quả của 3 agent, cần chép vào đó trước khi merge để mỗi con số có nguồn.

## 1. Sửa lại đề xuất ban đầu (số liệu thật)

- **ReadTheory không đạt 2 triệu lượt/tháng.** Similarweb 11/2026 ghi readtheory.org ~970 nghìn [V]. 14,9% lượt vào readtheory.com đến từ Việt Nam [V], tức là đã có nhu cầu.
- **Đề thi thật là tự luận ngắn, không phải trắc nghiệm.** Hà Nội 2025–2026: phần Đọc hiểu 4 điểm, 5 câu theo mức nhận biết → thông hiểu → vận dụng (viết 5–7 dòng). TP.HCM 2025: toàn tự luận, đọc hiểu gắn với viết [V]. App chỉ có trắc nghiệm kiểu ReadTheory sẽ lệch đề.
- **Ngữ liệu ngoài SGK là bắt buộc.** Công văn 3175/BGDĐT (2022), 3935 (2024) [V]; báo chí đề xuất "cần có ngân hàng ngữ liệu" [V].
- **"Offline AI, không cần đăng nhập" chưa làm được như câu chữ.** Local AI của V-Eco đang bị ẩn (`FECO_LOCAL_AI=false`), cần 8–12 GB RAM, chỉ có trên desktop; điện thoại chưa có AI trên máy [V, mã feco]. Mô hình 1–4B tiếng Việt chưa được kiểm chất lượng sinh câu hỏi [I].
- **Pháp lý.** Trẻ 11–15 tuổi cần cha mẹ đồng ý xử lý dữ liệu (Luật BVDLCN 91/2025, hiệu lực 1/1/2026; NĐ 356/2025) [V]. Luật AI 134/2025 hiệu lực 1/3/2026 [V].

## 2. Đối thủ: mạnh ở đâu, hở ở đâu

| Nhóm | Mạnh (phải làm được bằng) | Hở (chỗ ReadClue chen vào) |
|---|---|---|
| ReadTheory | Bài xếp mức 8 câu, lên/xuống cấp theo ngưỡng 90/70, đọc liên tục bài ngắn, miễn phí cơ bản [V] | Chỉ tiếng Anh, chỉ trắc nghiệm, một cấp tổng chung; học sinh chê nhàm, bực khi bị đẩy xuống bài dễ [V]; bản free 4 quiz/tuần [V] |
| CommonLit, Newsela, ReadWorks, Achieve3000 | Kho bài lớn có cấp độ, một bài nhiều mức đọc, báo cáo cho giáo viên [V] | Tiếng Anh, bám chuẩn Mỹ; gói trường hàng nghìn USD/năm [V] |
| NotebookLM, Wayground, ChatGPT/Gemini | Tạo quiz từ tài liệu tải lên, có giải thích kèm trích dẫn (NotebookLM) [V] | Không phân cấp, không theo chương trình, không có lộ trình; ưu đãi Gemini chỉ cho người ≥18 tuổi [V]; học sinh dùng để làm thay, báo chí lo "tắt não" [V] |
| Azota | Kênh phân phối qua giáo viên rất mạnh (~700 nghìn GV, 10 triệu HS năm 2022), chụp đề → OCR → giao bài [V] | Không có nội dung, không thích ứng; giáo viên tự lo ngữ liệu [V/I] |
| VietJack, Loigiaihay, Hoc247 | Lưu lượng lớn (Loigiaihay ~4,5 triệu/tháng), đủ lời giải SGK [V] | Khuyến khích chép văn mẫu, đi ngược yêu cầu ngữ liệu ngoài SGK [I] |
| OLM, Hocmai, VioEdu, Tuyensinh247 | Khoá học, kho đề ôn thi vào 10; VioEdu thích ứng cho Toán/Anh [V] | Không luyện kỹ năng đọc hiểu theo cấp độ; chưa thấy module Ngữ văn thích ứng [I] |

Chưa thấy app nào luyện đọc hiểu tiếng Việt theo cấp độ, có thích ứng, cho THCS [I; kèm bài tạp chí ĐHQGHN nói chưa có nghiên cứu hướng dẫn dùng AI dạy đọc hiểu].

## 3. Vì sao người ta dùng ReadClue

1. **Luyện đúng đề thi vào 10.** Ngữ liệu ngoài SGK, gắn nhãn thể loại (thơ, truyện, nghị luận, thông tin) và cấp độ, câu hỏi theo 3 mức như đề Hà Nội/TP.HCM. ReadTheory không có tiếng Việt; trang lời giải chỉ có bài trong SGK.
2. **Biết vì sao mình sai, chỉ ra được câu căn cứ.** Học sinh tô câu làm bằng chứng; app chấm câu trả lời ngắn theo rubric và chỉ lại đúng đoạn trong văn bản. Khác ChatGPT (làm thay) và Loigiaihay (chép đáp án): AI gợi mở, không làm hộ, nên giáo viên và phụ huynh yên tâm.
3. **Lộ trình riêng theo từng kỹ năng.** Thích ứng theo kỹ năng × thể loại (ví dụ giỏi nhận biết ở thơ, yếu suy luận ở nghị luận), không chỉ một cấp tổng như ReadTheory.
4. **Thử ngay, rẻ, an toàn cho trẻ.** Không cần tài khoản để thử, lõi luyện tập chạy không cần mạng, thu thập ít dữ liệu nhất, có luồng cha mẹ đồng ý đúng luật 2025–2026.

## 4. Danh sách tính năng và thứ tự

Nguyên tắc: làm trước những gì chứng minh được 4 lý do trên; AI là công cụ dựng nội dung và chấm, không phải điểm bán đầu tiên.

### P0, bản đầu (chứng minh lý do 1–4)

1. **Kho ngữ liệu có cấp độ:** khởi đầu ~120 bài (4 thể loại × lớp 6–9), chỉ dùng văn bản hết bản quyền hoặc được phép dùng; độ khó tính từ đặc trưng văn bản (âm tiết, độ dài câu, từ hiếm), tham chiếu ViMMRC 2.0 (bài và câu hỏi từ SGK Ngữ văn 1–12) để hiệu chỉnh.
2. **Câu hỏi soạn trước bằng mô hình lớn** theo khung 3 mức, giáo viên duyệt trước khi đưa vào kho (không phụ thuộc AI trên máy học sinh).
3. **Bài luyện kiểu đề thi:** 4–5 câu, trắc nghiệm để khởi động + trả lời ngắn.
4. **Smart Highlight:** tô câu căn cứ khi trả lời; trả lời sai thì hiện đoạn căn cứ đúng.
5. **Chấm câu trả lời ngắn theo rubric**, phản hồi gợi mở (gọi mô hình ở máy chủ; có lựa chọn khoá riêng như VietNotion/VietPDF).
6. **Bài xếp mức 8 câu,** lên/xuống cấp theo ngưỡng; giảm cảm giác bị phạt khi xuống cấp.
7. **Ôn câu sai:** tự đưa câu sai quay lại sau 1, 3, 7 ngày.
8. **Thử không cần tài khoản,** tiến độ lưu trên máy; đăng nhập có cha mẹ đồng ý mới đồng bộ.
9. **Chế độ giáo viên tối thiểu** (phục vụ cả hai phía từ đầu): tạo lớp, học sinh vào bằng mã lớp; giao bài từ kho; bảng điểm lớp theo kỹ năng × thể loại; xem câu trả lời ngắn và căn cứ học sinh đã tô.
10. **Duyệt câu hỏi:** giáo viên sửa hoặc duyệt câu hỏi AI soạn trước khi vào kho.

### P1, sau khi có người dùng thật

- Smart Import + AI Quiz Generator: dán văn bản, PDF có lớp chữ trước; ảnh chụp sau (Tesseract `vie` cho ảnh rõ). Câu hỏi gắn nhãn "AI tạo, chưa duyệt".
- Phân tích học tập cho học sinh và phụ huynh: kỹ năng × thể loại, tiến bộ theo tuần.
- Giáo viên mở rộng: nhập đề kiểu Azota, hạn nộp, nhắc bài, xuất bảng điểm.
- Trò chơi hoá nhẹ: chuỗi ngày, mục tiêu tuần, chống nhàm (lời chê chính về ReadTheory).

### P2, khi hạ tầng sẵn

- AI chạy trên máy: Local AI của V-Eco khi được bật lại (desktop ≥8 GB RAM); mô hình nhỏ trên điện thoại (Gemma 4 E2B / Qwen3.5 2B) chỉ để gợi ý, có bộ kiểm kết quả.
- OCR ảnh nghiêng mờ, chấm phần Viết (đoạn văn 6 điểm), đọc to văn bản.

## 5. Quyết định đã chốt (18/12/2026)

- **Nền tảng:** web trước (mở trên điện thoại và máy tính, cài như app); bản desktop V-Eco (Tauri) bọc lại sau.
- **Người dùng:** cả học sinh tự luyện lẫn giáo viên giao bài ngay từ bản đầu.
- **Repo:** `Qaci-Vietsoft/ReadClue`, riêng tư lúc đầu, cùng tổ chức với VietNotion, VietPDF, VietMail. Repo `thanhlnt3/f-ecosystem-software` không chứa mã app; khi lên VietLauncher, repo đó thêm `integrations/readclue/` ghim commit của ReadClue, như PR VietNotion 1.6. Không đặt trong repo VietNotion (công khai; kho ngữ liệu cần kiểm bản quyền trước khi mở).

## 6. Hướng kỹ thuật

Cùng stack VietNotion để dùng lại: máy chủ Rust (axum) + PostgreSQL, web React + Vite, desktop Tauri sau.

Dùng lại từ VietNotion:
- `vietnotion/crates/vn-text`: chuẩn hoá, bỏ dấu, giữ ánh xạ vị trí (nền cho Smart Highlight).
- `vietnotion/crates/search/src/tokenize.rs`: đếm âm tiết, câu (cho độ khó).
- `vietnotion/crates/llm-gateway` + `pii-shield`: mọi lời gọi mô hình qua che định danh; `hosted_model.rs` cho khoá riêng.
- Đóng gói V-Eco theo `f-app.toml` + `integrations/<app>/` khi lên VietLauncher.

## 7. Rủi ro

- **Bản quyền ngữ liệu:** thơ, truyện còn bản quyền không được đưa vào kho; cần danh sách nguồn được phép.
- **Chất lượng câu hỏi AI tiếng Việt chưa được đo:** cần bước giáo viên duyệt và bộ đo (như T14 của VietNotion).
- **Điện thoại bị hạn chế trong giờ học:** kênh chính là học ở nhà.

## 8. Kiểm chứng

- Mỗi con số trong brief có nguồn và nhãn [V]/[I].
- P0: 20 học sinh thử 2 tuần; đo tỉ lệ quay lại ngày 7, tỉ lệ câu AI được giáo viên duyệt, và điểm phần đọc hiểu trước/sau trên đề mẫu thi vào 10.

## Nguồn

_TODO: chép URL các nguồn đã tra (Similarweb, đề thi Hà Nội/TP.HCM, Công văn 3175/3935, Luật 91/2025, NĐ 356/2025, Luật AI 134/2025, mã feco, trang đối thủ…)._
