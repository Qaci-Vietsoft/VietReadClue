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
| ChatGPT, Gemini | [ChatGPT](https://help.openai.com/en/articles/11780217-using-study-mode-in-chatgpt) và [Gemini](https://support.google.com/gemini/answer/16448384?hl=en-ec) tạo câu hỏi, gợi ý, giải thích. Có thể yêu cầu [phản hồi theo rubric](https://academy.openai.com/en/public/clubs/higher-education-05x4z/blogs/built-for-better-teaching-5-gpts-every-faculty-member-should-use-2025-08-13) [V]. | Kiểm xem HS có tự sửa nhanh hơn khi đề, thang điểm, căn cứ và lần sửa nằm cùng một chỗ [I]. |
| Azota | [AI chấm tự luận](https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/cham-bai-thi-tu-luan/) theo tiêu chí GV, [gợi ý và làm lại](https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/cai-dat-che-do-luyen-tap/), [thống kê năng lực](https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/thong-ke-theo-nang-luc/) [V]. | So tổng phút từ soạn đến duyệt điểm trên cùng quy mô lớp, kể cả công sửa nháp [I]. |
| OLM | Có [đề Văn vào 10](https://olm.vn/chu-de/de-thi-thu-ki-tuyen-sinh-vao-10-4714892649), [báo cáo PH](https://olm.vn/index.php/gioi-thieu/phu-huynh-va-hoc-sinh) và đã [chấm tự luận Văn bằng AI trong thi thử tốt nghiệp THPT](https://olm.vn/bai-viet/23000-hoc-sinh-ca-nuoc-tham-gia-thi-thu-tot-nghiep-thpt-tren-may-tinh-cua-olm-675624313) [V]. | Chưa xác minh chức năng AI cho mọi đề riêng của GV THCS. So khả năng chuyển lỗi thành bài tiếp theo [I]. |
| HocKha | [Đề Hà Nội 2026](https://hockha.com/de-thi/tuyen-sinh-10/ha-noi-so-gddt-ngu-van-2026-ma-000) có đồng hồ. [Đề và chấm AI theo barem, nhận xét từng ý đều miễn phí](https://hockha.com/luyen-thi) [V]. | Đối chứng trực tiếp khi thử thu phí. Đo việc HS tự sửa và kết quả câu mới [I]. |
| Loigiaihay, VietJack | [Loigiaihay](https://loigiaihay.com/luyen-dang-doc-hieu-c122.html) và [VietJack](https://www.vietjack.com/tai-lieu-mon-ngu-van/ngu-lieu-ngoai-sgk-lop-9-phan-van-ban-nghi-luan.jsp) đều có ngữ liệu Đọc hiểu ngoài SGK [V]. | Kiểm xem phản hồi trên chính câu trả lời của HS giúp ích hơn tự đối chiếu đáp án ở đâu [I]. |
| HOCMAI, Tuyensinh247, VioEdu | [HOCMAI](https://hocmai.vn/khoa-hoc-truc-tuyen/3170/hm10-tong-on-ngu-van.html) và [Tuyensinh247](https://tuyensinh247.com/s3-co-lan-luyen-de-thi-thu-vao-10-mon-ngu-van-nam-2027-co-video-chua-k3992.html) có khoá Văn vào 10. [VioEdu](https://apps.apple.com/vn/app/vioedu-h%E1%BB%8Dc-sinh/id1504040583?platform=vision) có gói học trả phí [V]. | Hỏi PH đã trả cho phần chữa bài nào và còn thiếu gì sau khoá học [I]. |

## 3. Vì sao người ta dùng ReadClue

**Khác biệt cần chứng minh là vòng học hoàn chỉnh [I].**

> Làm bài → Chấm từng ý → Chỉ ý thiếu → Gợi mở → Tô căn cứ → Tự sửa → Luyện lại điểm yếu → Báo cáo tiến bộ.

Bắt đầu với lớp 9 ôn vào 10 qua giáo viên. HS thấy lời mình viết được tính điểm ở ý nào, tìm dẫn chứng trong văn bản rồi sửa một lần. GV duyệt điểm cả lớp và giao bài tiếp theo theo kỹ năng × thể loại. PH thấy điểm lần đầu, một lỗi cụ thể và việc tuần tới. Chưa có bằng chứng PH sẽ mua gói 79.000đ/tháng.

Xem [12 use case, ma trận bằng chứng và cách đo](use-cases.md). Dùng lại đề đã duyệt và giới hạn lượt chấm để giữ bản miễn phí. Học khi mất mạng ở P1. AI trên máy ở P2, chỉ đầu tư nếu giảm chi phí trên mỗi bài đạt chuẩn [I].

## 4. Danh sách tính năng và thứ tự

Ưu tiên phần giúp kiểm chứng vòng học trong demo và thử nghiệm. Danh sách chi tiết theo hạng giá trị (F01–F13) nằm ở [features.md](features.md). Tài liệu đó có mức so với từng đối thủ, lý do dùng và tiêu chí thành công của mỗi tính năng.

### P0, bản đầu

1. **Kho ngữ liệu có cấp độ:** khởi đầu ~120 bài (4 thể loại × lớp 6–9), chỉ dùng văn bản hết bản quyền hoặc được phép dùng; độ khó tính từ đặc trưng văn bản (âm tiết, độ dài câu, từ hiếm), tham chiếu ViMMRC 2.0 (bài và câu hỏi từ SGK Ngữ văn 1–12) để hiệu chỉnh.
2. **Câu hỏi soạn trước bằng mô hình lớn** theo khung 3 mức, giáo viên duyệt trước khi đưa vào kho (không phụ thuộc AI trên máy học sinh).
3. **Đề thi thử Đọc hiểu vào 10** theo mẫu Hà Nội, 5 câu tự luận trên thang 4. Bài luyện thường cũng chỉ có câu tự luận: 2 nhận biết, 2 thông hiểu, 1 vận dụng (chốt 12/2026).
4. **Smart Highlight:** tô câu căn cứ khi trả lời; xem gợi ý theo bậc, sửa một lần và đối chiếu đoạn đúng.
5. **Chấm câu trả lời ngắn theo rubric**, phản hồi gợi mở (gọi mô hình ở máy chủ; có lựa chọn khoá riêng như VietNotion/VietPDF).
6. **Bài xếp mức 8 câu,** lên/xuống cấp theo ngưỡng; giảm cảm giác bị phạt khi xuống cấp.
7. **Ôn câu sai:** tự đưa câu sai quay lại sau 1, 3, 7 ngày.
8. **Thử không cần tài khoản,** tiến độ lưu trên máy; đăng nhập có cha mẹ đồng ý mới đồng bộ.
9. **Chế độ giáo viên tối thiểu** (phục vụ cả hai phía từ đầu): tạo lớp, học sinh vào bằng mã lớp; giao bài từ kho; bảng điểm lớp theo kỹ năng × thể loại; xem câu trả lời ngắn và căn cứ học sinh đã tô.
10. **Nhập và duyệt đề riêng.** GV dán văn bản hoặc tải PDF có lớp chữ, sửa và duyệt câu AI soạn trước khi giao, kiểm tra điểm từng ý của cả lớp.
11. **Báo cáo PH tối thiểu (T30).** Điểm đề thử, kỹ năng yếu nhất và bài tuần tới, có bản mẫu trước demo tuần 3.

### P1, sau khi có người dùng thật

- GV nhập đề từ ảnh rõ và duyệt trước khi giao (T16).
- Học khi mất mạng, nộp và chấm khi có mạng lại (C5).
- Phân tích mở rộng cho học sinh và phụ huynh (T17): kỹ năng × thể loại, tiến bộ theo tuần.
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
- P0 thử với 20 học sinh trong 2 tuần. Đo [bốn chỉ số ở phụ lục E](use-cases.md#phụ-lục-e-đo-bốn-con-số-trong-thử-nghiệm), tỉ lệ câu AI được giáo viên duyệt và điểm trước/sau trên hai đề tương đương.

## Nguồn

_TODO: chép URL các nguồn đã tra (Similarweb, đề thi Hà Nội/TP.HCM, Công văn 3175/3935, Luật 91/2025, NĐ 356/2025, Luật AI 134/2025, mã feco, trang đối thủ…)._
