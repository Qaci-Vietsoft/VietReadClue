# ReadClue — Tính năng, so sánh và tiêu chí thành công

Tài liệu này trả lời bốn câu hỏi cho từng tính năng:
- Tính năng làm gì?
- So với ai, và so đến mức nào?
- Vì sao người dùng chọn app mình thay vì phương án khác?
- Khi nào thì tính tính năng đó là thành công?

Lập ngày 22/12/2026 từ [use-cases.md](use-cases.md), [roadmap.md](roadmap.md) và 12 change trong `openspec/changes/`.

Bản bảng tính: [readclue-features.xlsx](readclue-features.xlsx). File có 4 tab:
- **Ticket**: 44 ticket chia theo giai đoạn Draft, MVP, Thử nghiệm và 5 luồng song song.
- **Feature**: 72 feature (FR), mỗi FR 1–5 ngày công.
- **Test case**: 182 test có dữ liệu, các bước và kết quả đúng.
- **System design**: đánh giá các thành phần hệ thống.

Nhãn dùng trong tài liệu:
- **[V]**: đã đọc được ở nguồn.
- **[I]**: giả thuyết.
- **Chốt**: ngưỡng đã có trong use case, roadmap hoặc spec.
- **Đề xuất**: ngưỡng mới, cần nhóm chốt ở [mục 6](#6-ngưỡng-đề-xuất-cần-chốt).

## 1. Bốn chỉ số gốc và tính năng góp vào

Mọi tiêu chí bên dưới đều quy về bốn ngưỡng quyết định của thử nghiệm ([phụ lục E](use-cases.md#phụ-lục-e-đo-bốn-con-số-trong-thử-nghiệm)). Tính năng không đẩy được chỉ số nào thì không nằm trong P0.

| Chỉ số gốc (chốt) | Tính năng đẩy trực tiếp | Tính năng điều kiện |
|---|---|---|
| **E1.** GV tiết kiệm ≥ 30% thời gian | F07 soạn và giao, F03 duyệt điểm | F08 tài khoản GV, F01 chấm từng ý |
| **E2.** AI chấm khớp GV ≥ 85% | F01 chấm từng ý | F11 bộ đo, F03 ghi ý GV sửa |
| **E3.** HS quay lại ngày 7 ≥ 40% | F09 nhiệm vụ hôm nay, F02 vòng sửa | F06 kho bài, F10 xếp mức và ôn câu sai |
| **E4.** ≥ 30% PH chấp nhận 79.000đ/tháng | F04 báo cáo PH | F05 đề thi thử, F13 đồng ý và trang đặt trước |

## 2. So với ai, đến mức nào

Không so mọi tính năng với mọi đối thủ. Mỗi đối thủ nằm ở một mức, và mỗi mức có cách so riêng.

| Mức so | Đối thủ | Vì sao ở mức này | Cách so | Khi nào |
|---|---|---|---|---|
| **1. So trực tiếp, cùng đầu vào** | [HocKha][hk], [Azota][az], [OLM][olm] | Cùng làm đề Văn vào 10 hoặc chấm tự luận bằng AI. HocKha miễn phí cả đề lẫn chấm từng ý [V]. | Chạy cùng một bộ bài thiếu ý qua từng sản phẩm, ghi kết quả theo 8 bước (giao thức ở dưới). | Trước demo tuần 3. Lặp lại khi đối thủ ra tính năng mới. |
| **2. So hành vi thay thế** | ChatGPT/Gemini, Gauth/AI Hay/QANDA, gia sư, lớp ôn miễn phí ở trường | HS và PH dùng các lựa chọn này khi bí bài hoặc cần chữa bài, dù đó không phải app luyện Đọc hiểu. | Phỏng vấn và quan sát ([câu hỏi phỏng vấn](use-cases.md#câu-hỏi-phỏng-vấn)): khi bí, em làm gì? Sau khi nhận nhận xét, em có sửa không? | Tuần 0 và trong thử nghiệm. |
| **3. Mốc tham chiếu** | Loigiaihay/VietJack (kho đề), HOCMAI/Tuyensinh247/OLM VIP (giá), ReadTheory (cơ chế xếp mức) | Chỉ dùng để đặt mức tối thiểu hoặc mốc giá. Không đối đầu. | Đối chiếu tài liệu công khai. | Đã làm ở [phụ lục D](use-cases.md#phụ-lục-d-phương-án-thay-thế-và-mốc-giá). |
| **Không so** | CommonLit, Newsela, ReadWorks, Duolingo, ELSA… | Tiếng Anh hoặc ngoại ngữ. Khác người mua và khác đề thi. | — | — |

### Nguyên tắc "bằng" và "hơn"

- **Hơn** (khác biệt): chỉ đầu tư ở 4 tính năng hạng 1 (F01–F04). Ở đây phải cho thấy ReadClue làm được việc mà đối thủ mức 1 chưa làm, bằng kết quả của giao thức so trực tiếp.
- **Bằng** (vé vào cửa): với F05–F09, chỉ cần không kém phương án miễn phí gần nhất. Làm hơn mức này là tốn công sai chỗ.
- **Không so**: F11–F13 là điều kiện để chạy và đo, không phải lý do để chọn app.

### Giao thức so trực tiếp (mức 1)

1. **Bộ bài:** 1 văn bản theo mẫu Hà Nội 2026 và 3 câu trả lời thiếu ý: một câu nhận biết thiếu chi tiết, một câu thông hiểu nêu ý nhưng không có dẫn chứng, một câu vận dụng 5–7 dòng lạc ý. Thêm 1 bản gõ không dấu. Câu trả lời do nhóm tự viết, không dùng bài của HS thật.
2. **Chạy** bộ bài qua HocKha, Azota (chế độ luyện và chấm AI theo tiêu chí GV) và OLM (đề vào 10), rồi qua ReadClue.
3. **Ghi cho từng bước 1–8** của vòng học:
   - Có, Một phần hay Không.
   - Ảnh chụp màn hình.
   - Đáp án có bị lộ trước khi HS sửa không.
   - Số thao tác GV phải làm thêm.
   - Phút từ lúc nộp tới lúc có nhận xét.
4. **Cập nhật** các ô "Chưa rõ" ở [phụ lục A](use-cases.md#phụ-lục-a-đối-thủ-làm-được-bước-nào) thành Có hoặc Không.
5. **Kết luận:** chỉ tuyên bố lợi thế ở bước nào có ít nhất 2/3 đối thủ mức 1 được ghi "Không" hoặc "Một phần". Nếu cả ba đã làm đủ bước 2–6, chuyển khác biệt sang phía GV và PH (xem [mục 7](#7-điểm-dừng-và-đổi-hướng)).

## 3. Vì sao phải dùng app mình: trả lời từng phản bác

Mỗi dòng là một câu người dùng sẽ nói. Cột "Phải chứng minh" là điều ReadClue cần đo được, chưa phải kết quả đã có [I].

| Ai nói | Phản bác | ReadClue trả lời | Phải chứng minh bằng | Tính năng |
|---|---|---|---|---|
| PH, HS9 | "HocKha miễn phí cả đề lẫn chấm từng ý." | Sau khi có điểm, ReadClue cho con sửa ngay trên chính câu đó và giao đúng bài tiếp theo, chứ không dừng ở nhận xét. | Tỉ lệ sửa thành công ≥ 40%. Giao thức mức 1 ghi HocKha "Không" hoặc "Một phần" ở bước 6–7. | F02, F05, F09 |
| HS | "Hỏi ChatGPT nhanh hơn." | ChatGPT trả lời theo câu hỏi của em. ReadClue biết đề, barem, đoạn văn và lần sửa của em, nên chỉ đúng ý còn thiếu mà không đưa bài mẫu. | Bỏ sửa ≤ 40%. HS làm đúng câu cùng dạng ở bài mới (đo ngày 14). | F01, F02 |
| HS | "Gauth chụp ảnh là ra đáp án." | ReadClue không thi đua đưa đáp án nhanh. Lợi ích là lần sau em tự làm được, vì điểm thi Đọc hiểu là tự luận. | Chênh điểm lần đầu giữa đề ngày 1 và ngày 14. | F02, F05 |
| GV | "Azota đã có AI chấm tự luận." | ReadClue chấm theo từng ý và trích đúng lời HS chứng minh ý đạt, nên GV duyệt nhanh. Thẻ "ai cần chú ý" chỉ ra nhóm cần giao bài bù. | Phút duyệt giảm ≥ 30% so tuần 0. Tỉ lệ ý GV sửa ≤ 15%. | F01, F03 |
| GV | "Trường đã dùng OLM hoặc Google Classroom." | Không cần bỏ công cụ cũ. Gửi link lớp qua kênh lớp đang dùng, và xuất CSV khi cần nhập điểm. | GV tạo lớp và có HS đầu tiên trong ≤ 3 phút. | F08, F03 |
| GV | "Tự soạn câu bằng ChatGPT rồi nhập vào Azota." | Dán văn bản là có 5 câu đúng cấu trúc đề, kèm rubric từng ý dùng luôn để chấm, không phải nhập lại. | Phút soạn đến giao giảm ≥ 30%. ≥ 70% câu AI soạn được duyệt. | F07 |
| PH | "Con đã đi học thêm hoặc học lớp ôn ở trường." | Báo cáo tuần ghi điểm theo thang đề, một lỗi cụ thể có bằng chứng và việc tuần tới. Lớp học thêm hiếm khi gửi báo cáo như vậy. | ≥ 70% PH chọn đúng việc gợi ý. ≥ 30% chấp nhận giá. | F04 |
| PH | "Loigiaihay có đáp án, tự đối chiếu là được." | Đáp án không cho con biết mình thiếu ý nào trong câu của chính mình. | Như dòng HocKha. | F01, F02 |

**Nếu không chứng minh được:** dòng nào không có số đo đạt sau thử nghiệm thì bỏ khỏi lời giới thiệu sản phẩm. Không tuyên bố lợi thế từ ô "Chưa rõ".

## 4. Thứ tự ưu tiên

Mỗi tính năng có hai thứ tự riêng:
- **Hạng giá trị** cho biết tính năng quan trọng đến đâu với lý do dùng app.
- **Đợt làm** cho biết làm lúc nào, do phụ thuộc và khả năng chạy song song ([roadmap](roadmap.md#đợt-feature-theo-openspec-thứ-tự-làm)).

Một tính năng hạng 4 vẫn có thể làm ở đợt 1 nếu tính năng khác phải chờ nó, ví dụ F11 là cổng để bật F01.

| Hạng | Ý nghĩa | Nếu thiếu thì |
|---|---|---|
| **1 · Lý do chọn** | Khác biệt, phải hơn đối thủ mức 1 | Không có lý do dùng ReadClue thay HocKha hay Azota |
| **2 · Vé vào cửa** | Phải bằng phương án miễn phí gần nhất | Người dùng loại app ngay ở lần thử đầu |
| **3 · Giữ chân** | Tạo lý do quay lại | E3 hụt, PH không thấy tiến bộ để trả tiền |
| **4 · Điều kiện** | Để chạy hợp pháp và đo được | Không được thử nghiệm, không biết đã đạt hay chưa |

| Mã | Tính năng | Hạng | So | Bước vòng học | Đợt | Ticket · change | Chỉ số gốc |
|---|---|---|---|---|---|---|---|
| F01 | Chấm từng ý có trích dẫn | 1 | Hơn | 2–3 | 1 | [T23][t23] · `add-rubric-item-grading` | E2, E1 |
| F02 | Vòng sửa: gợi mở 3 bậc, tô căn cứ, sửa một lần | 1 | Hơn | 3–6 | 2 | [T26][t26] · `add-revise-loop` | E3 |
| F03 | GV duyệt điểm theo ý, thẻ "ai cần chú ý", CSV | 1 | Hơn | 2–3, 7 | 2 | [T33][t33] · `add-class-grading-review` | E1, E2 |
| F04 | Báo cáo PH tối thiểu | 1 | Hơn | 8 | 3 | [T30][t30] · `add-parent-report` | E4 |
| F05 | Đề thi thử Đọc hiểu vào 10 | 2 | Bằng HocKha | 1–2 | 2 | [T31][t31] · `add-mock-exam` | E4, E3 |
| F06 | Kho 60 bài / 300 câu và dây chuyền soạn | 2 | Bằng Loigiaihay | 1, 7 | 1 | [T25][t25] · `add-content-pipeline` | E3 |
| F07 | GV nhập văn bản riêng, AI soạn, duyệt, giao | 2 | Bằng Azota + ChatGPT | chuẩn bị | 2 | [T32][t32] · `add-teacher-import` | E1 |
| F08 | Tài khoản GV Google, vào lớp bằng link/QR | 2 | Bằng Azota, Classroom | chuẩn bị | 1 | [T27][t27] · `add-teacher-accounts` | E1 |
| F09 | Làm quen 3 bước, nhiệm vụ hôm nay, mục tiêu tuần | 3 | Bằng OLM | 7 | 2 | [T34][t34] · `add-daily-mission` | E3 |
| F10 | Đã có: xếp mức 8 câu, ôn câu sai 1/3/7 ngày, thử không tài khoản | 3 | Bằng ReadTheory | 1, 7 | 0 | T22 · `add-baseline-specs` | E3 |
| F11 | Bộ đo chất lượng chấm | 4 | — | — | 1 | [T24][t24] · `add-grading-eval` | E2 |
| F12 | Bản demo và lớp mẫu, kịch bản 7 phút | 4 | — | tất cả | 3 | [T28][t28] · `deploy-demo` | — |
| F13 | Đồng ý PH, đo thử nghiệm, trang đặt trước giá | 4 | — | điều kiện 1, 8 | 4 | [T29][t29] · `prepare-pilot` | cả bốn |

**Khi trễ, cắt theo thứ tự:** phần mở rộng của F09 (mục tiêu tuần, tổng kết tuần) → link/QR của F08 → PDF của F07 (chỉ giữ dán chữ). **Không cắt** F01, F02, F05, F04 vì đây là bốn phần chính của kịch bản demo.

## 5. Chi tiết từng tính năng

Mỗi tính năng có:
- **Làm gì**: tóm tắt phạm vi. Yêu cầu đầy đủ nằm trong spec của change.
- **Bằng ai / hơn ở đâu**: mức so ở mục 2.
- **Vì sao dùng app mình**: lý do người dùng thấy được.
- **Thành công khi**: chỉ số, ngưỡng, cách đo và lúc đo.
- **Nếu hụt**: phương án thay thế.

### Hạng 1 · Lý do chọn

#### F01. Chấm từng ý có trích dẫn · T23 · đợt 1

**Làm gì:**
- Mô hình chấm theo từng ý rubric. Ý được tính đạt phải kèm `trich`, là cụm từ có thật trong bài làm (so khớp không dấu).
- Điểm câu cộng từ trọng số các ý đạt, không lấy điểm mô hình tự cho.
- Góp ý bị lọc để không lộ từ khoá của ý còn thiếu.
- Có trần lượt gọi mô hình. Hết trần thì chấm từ khoá và báo rõ cho HS.
- Bài luyện chỉ có câu tự luận. Câu trắc nghiệm chỉ còn trong đề thật đã công bố và bài đã nộp trước đây; các câu ấy có giải thích riêng cho từng phương án sai.

**Bằng ai / hơn ở đâu:**
- Bằng HocKha (nhận xét từng ý) và Azota (AI chấm theo tiêu chí GV).
- Hơn: trích đúng lời HS làm bằng chứng cho từng ý, chặn mô hình bịa ý đạt, và không lộ ý còn thiếu.

**Vì sao dùng app mình:**
- HS thấy rõ câu nào của mình được tính điểm.
- GV kiểm một ý chỉ bằng một cái nhìn, không phải đọc lại cả bài.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Khớp đạt/không đạt với GV | ≥ 85% (chốt) | `eval-grading` trên ≥ 80 bài (F11) | Trước khi bật `READCLUE_AI_GRADING` |
| Sai số tuyệt đối trung bình | ≤ 0,2 trên thang 0–1 (chốt) | như trên | như trên |
| Ý đạt có `trich` nằm trong bài làm | 100% (chốt) | test tự động | CI |
| Góp ý lộ từ khoá ý còn thiếu | 0 lần trên bộ đo (chốt) | test bộ lọc và `eval-grading` | CI và trước demo |
| Lượt rơi về chấm từ khoá | ≤ 5% lượt chấm (đề xuất) | đếm lý do chấm dự phòng trong nhật ký | Demo, thử nghiệm |
| Thời gian chấm một câu | p95 ≤ 10 giây (đề xuất) | nhật ký máy chủ | Thử nghiệm |
| Chi phí mô hình | ≤ 7.900đ mỗi HS hoạt động mỗi tháng, tức ≤ 10% giá gói (đề xuất) | số lời gọi × đơn giá Gemini | Thử nghiệm |

**Nếu hụt:**
- **Độ khớp dưới 85%:** HS chỉ nhận chấm từ khoá. AI chỉ chạy ở màn GV duyệt (F03), và GV xác nhận trước khi trả điểm.
- **Chi phí vượt trần:** dùng lại kết quả của đề đã duyệt và giảm số lượt chấm miễn phí.

#### F02. Vòng sửa: gợi mở 3 bậc, tô căn cứ, sửa một lần · T26 · đợt 2

**Làm gì:**
- Đọc văn bản trước, câu hỏi chỉ hiện sau khi bấm "Đã đọc xong".
- HS tô căn cứ theo cụm từ.
- Câu sai lần đầu không hiện đáp án. HS thấy danh sách ý đã nêu và còn thiếu, rồi mở gợi ý theo thứ tự: bậc 1 chỉ đoạn cần đọc lại, bậc 2 đặt câu hỏi gợi mở, bậc 3 tô câu căn cứ.
- HS được sửa đúng một lần, hoặc bỏ sửa để xem đáp án.
- Điểm lần đầu bị khoá. Điểm lần sửa ghi riêng.

**Bằng ai / hơn ở đâu:**
- Bằng Azota (gợi ý và làm lại) và ChatGPT Study mode (hỏi gợi mở).
- Hơn: gợi ý gắn với đúng ý còn thiếu và đoạn văn của đề, không bậc nào đưa đáp án, và HS so được điểm hai lần trên cùng câu. Theo [V], Study mode đôi khi vẫn đưa đáp án trực tiếp.

**Vì sao dùng app mình:**
- Đây là bước biến điểm số thành việc học. Phương án miễn phí dừng ở nhận xét hoặc đáp án.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Sửa thành công: số câu tăng ≥ 1 ý sau sửa / số câu thiếu ý ở lần đầu | ≥ 40% (đề xuất) | sự kiện `sua_bai` (F13), điểm lần đầu và lần sửa của bài giao | Thử nghiệm |
| Bỏ sửa: số câu xem đáp án mà không sửa / số câu thiếu ý | ≤ 40% (đề xuất) | sự kiện `bo_sua`, cần thêm vào F13 | Thử nghiệm |
| Câu thiếu ý có mở ít nhất một gợi ý | ≥ 50% (đề xuất) | sự kiện `xem_goi_y`, bậc gợi ý cao nhất đã dùng | Thử nghiệm |
| Đáp án lộ trước khi sửa hoặc bỏ sửa | 0 trường hợp (chốt) | test API: câu chưa chốt không trả đáp án, giải thích hay căn cứ đúng | CI |
| Tô cụm từ trên điện thoại 390px | Làm được bằng ngón tay, văn bản luôn nhìn thấy (chốt) | kiểm tay theo kịch bản demo | Trước demo |

**Nếu hụt:**
- **Bỏ sửa cao:** rút gợi ý bậc 1 và bậc 2 thành một bước, và hiện ngay ý còn thiếu kèm đoạn cần đọc.
- **Sửa thành công thấp:** xem lại rubric và gợi ý của từng ý, dùng chính dữ liệu GV sửa ở F03.

#### F03. GV duyệt điểm theo ý, thẻ "ai cần chú ý", xuất CSV · T33 · đợt 2

**Làm gì:**
- Đầu bảng điểm có ba thẻ: kỹ năng × thể loại yếu nhất của lớp, HS chưa nộp, HS tụt điểm.
- Chi tiết bài làm hiện từng ý, cụm `trich` được tô trong câu trả lời của HS.
- GV đổi được phán định đạt/không đạt của từng ý. Điểm tính lại theo trọng số, phán định của AI vẫn được giữ để đối chiếu.
- GV xác nhận "đã kiểm" từng bài và "duyệt xong" từng bài giao.
- Xuất CSV chỉ có biệt danh HS.

**Bằng ai / hơn ở đâu:**
- Bằng Azota (AI chấm, thống kê năng lực).
- Hơn: duyệt theo từng ý có bằng chứng thay vì duyệt cả bài, và thẻ "ai cần chú ý" chỉ ra nhóm cần giao bài bù.

**Vì sao dùng app mình:**
- GV giảm công chấm.
- Mỗi lần GV sửa một ý, rubric và AI có thêm dữ liệu để chỉnh.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Phút từ bài nộp đầu tới "duyệt xong", so tuần 0 | Giảm ≥ 30%, lấy trung vị theo GV (chốt, phần chấm của E1) | mốc `reviewed_at` và nhật ký GV | Thử nghiệm |
| Ý GV sửa / ý AI chấm đã được GV kiểm | ≤ 15% (đề xuất). Báo kèm độ phủ kiểm, tách riêng chấm từ khoá | bảng `answer_item_reviews` | Thử nghiệm |
| GV thấy thẻ "ai cần chú ý" đúng với nhận định của mình | ≥ 4/5 lớp (đề xuất) | phỏng vấn GV | Thử nghiệm |
| CSV mở đúng tiếng Việt trong Excel và Google Sheets | Đạt (chốt) | test, kiểm tay | CI, trước demo |

**Nếu hụt:**
- **Phút duyệt chưa giảm:** ghi lại thao tác GV làm nhiều nhất và rút gọn bước đó trước khi mở rộng.
- **Tỉ lệ sửa cao:** sửa rubric ở những câu bị sửa nhiều nhất trước, rồi mới đổi mô hình.

#### F04. Báo cáo phụ huynh tối thiểu · T30 · đợt 3

**Làm gì:**
- GV mở báo cáo tuần của một HS từ bảng lớp.
- Báo cáo gồm điểm Đọc hiểu ước tính của lần đầu theo thang đề (Hà Nội: /4), một kỹ năng yếu nhất kèm số câu quan sát và một ví dụ ý còn thiếu, và một việc tuần tới.
- Thiếu dữ liệu thì ghi "chưa đủ bài để nhận xét".
- Báo cáo đi qua ba trạng thái nháp → đã kiểm → đã gửi. Chỉ gửi qua kênh PH đã đồng ý.
- Không có tường phí.

**Bằng ai / hơn ở đâu:**
- Bằng OLM (báo cáo PH) và SISAP (nhận xét của GV).
- Hơn: điểm theo thang đề thi thật, một lỗi cụ thể có bằng chứng, và một việc làm được ngay. Báo cáo không phải bảng phần trăm.

**Vì sao dùng app mình:**
- PH biết con nên làm gì tuần tới. Đây là lý do trả tiền đang được kiểm.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Hộ chấp nhận giá / hộ nhận được báo cáo kèm giá | ≥ 30%, với 20 hộ cần ≥ 6 hộ (chốt, E4) | trang đặt trước (F13), chốt sau 72 giờ | Cuối thử nghiệm |
| PH nói đúng việc gợi ý khi được hỏi lại | ≥ 70% (đề xuất, số đo của UC-08) | 1 câu hỏi kèm trang đặt trước, phỏng vấn | Cuối thử nghiệm |
| Phút GV kiểm và chốt một báo cáo | Trung vị ≤ 2 phút (đề xuất) | mốc nháp → đã kiểm | Thử nghiệm |
| Báo cáo thiếu dữ liệu ghi đúng câu mặc định | 100% (chốt) | test | CI |

**Nếu hụt:**
- **Đạt mức PH hiểu nhưng giá trượt:** thử bán gói trung tâm hoặc gói trường ([mục 7](#7-điểm-dừng-và-đổi-hướng)).
- **PH không hiểu báo cáo:** đổi câu chữ và bố cục, rồi đo lại trước khi kết luận về giá.

### Hạng 2 · Vé vào cửa

#### F05. Đề thi thử Đọc hiểu vào 10 · T31 · đợt 2

**Làm gì:**
- Mẫu đề gắn với tỉnh và năm. Làm Hà Nội 2026 trước: 5 câu, 0,5 + 0,5 + 1 + 1 + 1 = 4 điểm.
- Có đồng hồ, nhắc khi còn 5 phút, hết giờ tự nộp. Tải lại trang không mất bài.
- Chấm theo thang đề từ kết quả chấm từng ý của F01.
- Điểm lần đầu bị khoá. Có nhận xét từng câu và điểm theo mức.
- Chế độ chữa dùng vòng sửa của F02.
- Văn bản và câu của đề không xuất hiện trong bài luyện.

**Bằng ai / hơn ở đâu:**
- Phải bằng HocKha, vốn miễn phí: đúng cấu trúc đề, có đồng hồ, chấm từng câu.
- Hơn: chữa ngay sau khi khoá điểm, và lỗi trong đề chuyển thành nhiệm vụ hôm nay (F09) và báo cáo PH (F04).

**Vì sao dùng app mình:**
- Đây không phải lý do chọn app. Lý do là phần chữa và luyện tiếp sau đề.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Đề Hà Nội 2026 tương đương, đủ câu đã duyệt | 2 đề (chốt) | kiểm cấu trúc khi nạp | Trước demo |
| Chênh điểm trung bình giữa 2 đề trên cùng nhóm | ≤ 0,5/4 (đề xuất, để phép so trước/sau có nghĩa) | nhóm thử nội bộ làm cả 2 đề theo thứ tự đảo | Trước thử nghiệm |
| Lượt bắt đầu đề có nộp được, kể cả tự nộp | ≥ 80% (đề xuất) | `nop_de_thu`, cùng sự kiện mới `bat_dau_de_thu` | Thử nghiệm |
| HS chuyển sang chữa ít nhất 1 câu sau khi xem điểm | ≥ 50% (đề xuất, bằng chứng hơn HocKha) | sự kiện mới `mo_che_do_chua` | Thử nghiệm |
| Tải lại trang giữa đề | Không mất bài, đồng hồ không dừng (chốt) | test e2e | CI |

**Nếu hụt:**
- **Chênh điểm hai đề lớn:** thay câu lệch, giữ cấu trúc.
- **Ít HS vào chế độ chữa:** đưa nút chữa lên ngay cạnh điểm, và để GV giao chữa như một bài giao.

#### F06. Kho 60 bài / 300 câu và dây chuyền soạn · T25 · đợt 1

**Làm gì:**
- Mỗi bài ghi nguồn và căn cứ giấy phép.
- Lệnh `draft-content` soạn 5 câu đúng cấu trúc đề, kèm rubric và giải thích phương án. Câu soạn ra luôn vào hàng duyệt.
- Độ khó hiệu chỉnh bằng bảng tần suất âm tiết và hồi quy theo nhãn lớp.
- Câu đã duyệt được xuất về repo.

**Bằng ai / hơn ở đâu:**
- Bằng Loigiaihay và VietJack về số văn bản ngoài SGK.
- Hơn: mỗi câu có cấp độ và rubric từng ý để chấm, và nguồn hợp lệ bản quyền.

**Vì sao dùng app mình:**
- Thiếu kho thì không có nhiệm vụ hôm nay và không có đề thi thử.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Số bài và câu đã duyệt | 60 bài (15 mỗi thể loại) và 300 câu (chốt). 120 bài trước thử nghiệm nếu kịp | `seed --check` báo độ phủ | Trước demo |
| Bài có nguồn và căn cứ giấy phép | 100% (chốt) | `seed --check` | CI |
| Tương quan hạng giữa mức tính ra và lớp | ≥ 0,6 trên tập kiểm giữ riêng (chốt) | `calibrate-difficulty` | Trước demo |
| Câu xếp mức ở mỗi mức 2–9 | ≥ 3 câu (chốt) | `seed --check` | Trước demo |
| Câu AI soạn được duyệt nguyên hoặc sửa nhẹ | ≥ 70% (đề xuất) | cờ `edited_before_review`, số câu loại | Trong lúc soạn |

**Nếu hụt:**
- **Không đủ văn bản hợp lệ:** dồn vào văn bản nhóm tự viết và văn bản riêng của GV (F07).
- **Tỉ lệ duyệt thấp:** sửa lời nhắc soạn câu trước khi soạn tiếp.

#### F07. GV nhập văn bản riêng, AI soạn, duyệt, giao · T32 · đợt 2

**Làm gì:**
- GV dán văn bản hoặc chọn PDF có lớp chữ. Chữ được tách ngay trên trình duyệt.
- AI soạn 5 câu theo 3 mức kèm rubric. GV sửa, duyệt hoặc loại từng câu, rồi giao cho lớp mình.
- Văn bản thuộc riêng GV đó, không vào kho chung.
- App ghi mốc thời gian từ lúc dán đến lần giao đầu.

**Bằng ai / hơn ở đâu:**
- Bằng cách làm phổ biến: soạn bằng ChatGPT rồi nhập vào Azota.
- Hơn: một bước thay cho hai công cụ, và rubric soạn ra dùng luôn cho F01 và F03.

**Vì sao dùng app mình:**
- GV dùng được văn bản mình chọn. Đây là phần soạn của E1.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| Phút từ dán hoặc tải văn bản đến lần giao đầu, so tuần 0 | Giảm ≥ 30% (chốt, phần soạn của E1) | `pasted_at` → `first_assigned_at` và nhật ký GV | Thử nghiệm |
| Câu AI soạn được duyệt (nguyên hoặc sửa) | ≥ 70%, loại ≤ 30% (đề xuất) | trạng thái câu, cờ sửa trước duyệt | Thử nghiệm |
| Văn bản riêng lộ sang GV khác hoặc HS ngoài lớp | 0 trường hợp (chốt) | test phân quyền | CI |
| Tách chữ PDF có lớp chữ, tiếng Việt có dấu | Đúng ≥ 9/10 tệp mẫu (đề xuất) | bộ tệp mẫu do GV gửi | Trước thử nghiệm |

**Nếu hụt:**
- **Thời gian chưa giảm:** tìm bước tốn công nhất (thường là sửa câu) và cải thiện lời nhắc soạn câu trước khi thêm tính năng nhập.
- **PDF tách chữ lỗi:** chỉ giữ dán chữ ở P0.

#### F08. Tài khoản GV Google, vào lớp bằng link/QR · T27 · đợt 1

**Làm gì:**
- GV đăng nhập bằng Google và có nhiều lớp.
- HS vào lớp bằng link hoặc QR, không cần gõ mã. GV đổi được mã lớp.
- GV xoá được HS cùng toàn bộ bài làm.
- Khoá GV cũ chỉ còn dùng để nhận lớp cũ về tài khoản.

**Bằng ai / hơn ở đâu:**
- Bằng Azota và Google Classroom về cách vào lớp. Không cần hơn.

**Vì sao dùng app mình:**
- Không phải lý do chọn app. Thiếu tính năng này thì GV không dùng được F03 và F07.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| GV mới, từ đăng nhập đến lớp có HS đầu tiên | ≤ 3 phút (đề xuất) | quan sát buổi hướng dẫn GV | Tuần 0 thử nghiệm |
| Yêu cầu theo lớp không phải của GV đang đăng nhập | Bị từ chối 100% (chốt) | test phân quyền | CI |
| Đường ra mạng ngoài gateway | Chỉ có tải khoá công khai Google (chốt) | `no_bypass.rs` | CI |

**Nếu hụt:** giữ cách gõ mã lớp song song với link.

### Hạng 3 · Giữ chân

#### F09. Làm quen 3 bước, nhiệm vụ hôm nay, mục tiêu tuần · T34 · đợt 2

**Làm gì:**
- **Làm quen:** chọn lớp → mục tiêu và số phút mỗi ngày → xếp mức. Bước nào cũng bỏ qua được.
- **Nhiệm vụ hôm nay:** 1 bài mới theo ô kỹ năng × thể loại yếu nhất, cộng các câu sai đến hạn. Có ước lượng số phút.
- **Mục tiêu tuần và tổng kết tuần:** tạo ngay trên máy.
- Không có bảng xếp hạng. Mọi dữ liệu nằm trên máy.

**Bằng ai / hơn ở đâu:**
- Bằng OLM (cá nhân hoá) và chuỗi ngày kiểu app ngoại ngữ.
- Hơn: bài được chọn theo lỗi trong lần làm đầu, không chỉ theo điểm trung bình.

**Vì sao dùng app mình:**
- HS biết mỗi ngày nên làm gì, trong bao nhiêu phút.

**Thành công khi:**

| Chỉ số | Ngưỡng | Đo thế nào | Lúc đo |
|---|---|---|---|
| HS nộp bài luyện ngày 7 / HS bắt đầu ngày 1 | ≥ 40%, báo theo từng nhóm (chốt, E3) | bảng `events` (F13) | Thử nghiệm |
| HS mới qua hết làm quen, kể cả bỏ qua bước | ≥ 80% (đề xuất) | sự kiện mới `xong_lam_quen` | Thử nghiệm |
| Ngày có mở app mà hoàn thành bài mới của nhiệm vụ | ≥ 50% (đề xuất) | `nop_bai_luyen` kèm cờ mới "thuộc nhiệm vụ" | Thử nghiệm |
| Dữ liệu tự luyện gửi lên máy chủ | 0 (chốt) | test mạng | CI |

**Nếu hụt:** nếu chỉ nhóm "GV giao" đạt E3, dồn vào kênh GV giao nhiệm vụ và giảm đầu tư cho phần tự luyện.

#### F10. Đã có: xếp mức, ôn câu sai, thử không tài khoản · T22

**Làm gì:**
- Bài xếp mức 8 câu, lên hoặc xuống cấp theo ngưỡng.
- Câu sai quay lại sau 1, 3 và 7 ngày.
- Thử app không cần tài khoản, tiến độ lưu trên máy.
- Lớp học tối thiểu.

**Bằng ai:** ReadTheory (cơ chế xếp mức).

**Thành công khi:**
- Test hành vi nền của `add-baseline-specs` xanh (chốt).
- Không bước nào bắt HS tạo tài khoản.

### Hạng 4 · Điều kiện

#### F11. Bộ đo chất lượng chấm · T24 · đợt 1

**Làm gì:**
- Bộ `content/eval/grading.jsonl` gồm ≥ 80 bài làm có nhãn từng ý do GV gán.
- Lệnh `eval-grading` in độ khớp, sai số và danh sách bài lệch.
- Chế độ `--kiem` chạy trong CI mà không gọi mô hình.

**Thành công khi:**
- Có ≥ 80 bài phủ đủ ba mức, có bài lạc đề, gõ không dấu và chép nguyên văn (chốt).
- Mọi nhãn gắn với băm rubric (chốt).
- Đổi mô hình chỉ cần đổi `READCLUE_LLM_*` rồi chạy lại (chốt).
- Nếu có 2 GV gán nhãn, báo thêm mức đồng thuận giữa hai người. Còn chờ chốt.

#### F12. Bản demo và lớp mẫu · T28 · đợt 3

**Làm gì:**
- Triển khai lên Cloudflare Pages, Azure Container Apps và Neon.
- Chế độ dữ liệu giả lập dùng cơ sở dữ liệu riêng.
- `seed --demo` tạo lớp 25 HS có lịch sử 2 tuần.
- Viết `docs/demo-script.md` cho kịch bản 7 phút.

**Thành công khi:**
- Kịch bản chạy trên bản đã triển khai 2 lần liên tiếp không lỗi (chốt).
- Có phương án chạy tiếp khi mô hình lỗi (chốt).
- Dữ liệu demo không lẫn với dữ liệu thật (chốt).

#### F13. Đồng ý PH, đo thử nghiệm, trang đặt trước giá · T29 · đợt 4

**Làm gì:**
- HS vào lớp thật ở trạng thái chờ. GV xác nhận đã có phiếu đồng ý thì máy chủ mới lưu bài làm.
- Có trang chính sách, đường rút lại đồng ý và xoá dữ liệu.
- Bảng `events` ẩn danh.
- Trang thống kê 4 chỉ số.
- Trang đặt trước 79.000đ, chưa thu tiền.

**Thành công khi:**
- 100% HS lớp thật có xác nhận hợp lệ (chốt).
- Yêu cầu xoá được xử lý trong ≤ 72 giờ (đề xuất).
- Không có nội dung bài làm trong `events` (chốt).
- Mỗi chỉ số báo đủ tử số, mẫu số và dữ liệu thiếu (chốt).

### Chưa làm ở P0

| Mức | Tính năng | Mở change khi |
|---|---|---|
| P1 | Học khi mất mạng (C5), mã khôi phục (C6), nhập đề từ ảnh (T16), trung tâm nhiều lớp (UC-09), huy hiệu (T19), phân tích mở rộng (T17) | Có kết quả thử nghiệm và tín hiệu nhu cầu từ GV hoặc trung tâm |
| P2 | AI trên máy, OCR ảnh khó, chấm phần Viết, đọc to | Có bộ đo riêng; AI trên máy chỉ làm khi giảm được chi phí trên mỗi bài đạt chuẩn |
| Không làm | Giải bài hộ, văn mẫu để chép, bảng xếp hạng công khai, môn ngoài Ngữ văn | — |

## 6. Ngưỡng đề xuất cần chốt

Các ngưỡng sau mới do tài liệu này đề xuất. Chưa có trong spec hay roadmap.

| Ngưỡng | Tính năng | Vì sao đặt mức này [I] |
|---|---|---|
| Rơi về chấm từ khoá ≤ 5%, p95 ≤ 10 giây | F01 | Nếu vượt, buổi demo và trải nghiệm HS sẽ lộ chỗ yếu |
| Chi phí mô hình ≤ 7.900đ mỗi HS hoạt động mỗi tháng | F01 | Giữ được bản miễn phí với giá gói 79.000đ |
| Sửa thành công ≥ 40%, bỏ sửa ≤ 40%, mở gợi ý ≥ 50% | F02 | Số đo trực tiếp của khác biệt chính |
| Ý GV sửa ≤ 15% | F03 | Nếu cao hơn, GV sẽ chấm lại gần như cả bài và E1 không đạt |
| PH nói đúng việc gợi ý ≥ 70%, GV kiểm báo cáo ≤ 2 phút | F04 | Báo cáo phải dễ hiểu trước khi hỏi giá |
| Chênh điểm 2 đề ≤ 0,5/4, chuyển sang chữa ≥ 50%, nộp được ≥ 80% | F05 | So trước/sau có nghĩa, và có bằng chứng hơn HocKha |
| Câu AI soạn được duyệt ≥ 70% | F06, F07 | Dưới mức này, soạn tay nhanh hơn |
| Tách chữ PDF đúng ≥ 9/10, GV có lớp trong ≤ 3 phút | F07, F08 | Đây là các bước GV thường bỏ cuộc |
| Qua hết làm quen ≥ 80%, hoàn thành nhiệm vụ ≥ 50% số ngày mở app | F09 | Dấu hiệu sớm trước khi có số ngày 7 |

Khi chốt, ghi ngưỡng vào `design.md` hoặc tasks của change tương ứng.

Một số ngưỡng cần loại sự kiện mà `prepare-pilot` chưa có. Bản thiết kế hiện chỉ có `nop_de_truoc`, `nop_de_sau`, `nop_bai_luyen`, `nop_de_thu`, `xem_goi_y` và `sua_bai`. Cần thêm:
- `bo_sua` (F02).
- `bat_dau_de_thu` và `mo_che_do_chua` (F05).
- `xong_lam_quen` và cờ "thuộc nhiệm vụ" trên `nop_bai_luyen` (F09).

Nếu chốt các ngưỡng này, cập nhật change `prepare-pilot` bằng `/openspec-update-change`.

## 7. Điểm dừng và đổi hướng

| Kết quả | Quyết định |
|---|---|
| E2 dưới 85% | Không trả điểm AI trực tiếp cho HS. AI chỉ hỗ trợ GV duyệt ở F03. Demo ghi nhãn "thử nghiệm". |
| E1 dưới 30% | Không mở rộng F07 và F03. Tìm bước còn tốn công trước. |
| E3 hụt nhưng nhóm GV giao đạt | Ưu tiên kênh GV giao bài, giảm đầu tư cho phần tự luyện. |
| E4 dưới 30% | Không thu tiền PH ở vòng sau. Thử gói trung tâm hoặc gói trường, so với cách gia đình đang được GV chữa bài miễn phí. |
| Giao thức mức 1 cho thấy HocKha, Azota hoặc OLM đã nối đủ bước 2–6 | Không cạnh tranh ở luyện đề cho HS. Dồn khác biệt vào F03, F07 (GV) và F04 (PH). |

[hk]: https://hockha.com/luyen-thi
[az]: https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/cham-bai-thi-tu-luan/
[olm]: https://olm.vn/chu-de/de-thi-thu-ki-tuyen-sinh-vao-10-4714892649
[t23]: ../tickets/T23-cham-tung-y-rubric-bang-gemini.md
[t24]: ../tickets/T24-bo-do-chat-luong-cham.md
[t25]: ../tickets/T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md
[t26]: ../tickets/T26-vong-sua-goi-y-ba-bac-to-cum-tu.md
[t27]: ../tickets/T27-tai-khoan-giao-vien-dang-nhap-google-vao-lop-bang-link.md
[t28]: ../tickets/T28-trien-khai-demo-lop-mau-kich-ban-7-phut.md
[t29]: ../tickets/T29-chuan-bi-thu-nghiem-dong-y-ph-chi-so-dat-truoc.md
[t30]: ../tickets/T30-bao-cao-phu-huynh-toi-thieu.md
[t31]: ../tickets/T31-de-thi-thu-doc-hieu-vao-10-theo-mau-tinh.md
[t32]: ../tickets/T32-giao-vien-nhap-van-ban-rieng-ai-soan-cau-duyet-giao.md
[t33]: ../tickets/T33-bang-diem-ai-can-chu-y-giao-vien-sua-tung-y-xuat-csv.md
[t34]: ../tickets/T34-lam-quen-3-buoc-va-nhiem-vu-hom-nay.md
