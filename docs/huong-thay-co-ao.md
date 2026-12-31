# Hướng "học cùng thầy cô ảo"

Ghi ngày 31/12/2026, từ góp ý: chưa rõ pain point, thêm game và chuyển động, nghĩ kỹ hơn về người dùng, học Văn thích trực tiếp, người ảo có giọng truyền cảm và biết giải thích.

## Pain point muốn giải

> Em lớp 9 ngồi học một mình buổi tối, gặp một văn bản lạ. Em đọc hết mà không biết câu hỏi đang hỏi gì và phải viết ý nào trước. Mở đáp án ra thì thấy bài mẫu, nhưng không biết bài **của em** thiếu gì.

Đây **không** phải "thiếu đề văn". Đề trên mạng rất nhiều (đọc ngày 31/12/2026, số do các trang tự ghi): [HocKha](https://hockha.com/luyen-thi) 501 đề các môn, 34 đề Ngữ văn vào 10, miễn phí; [VietJack](https://vietjack.com/tai-lieu-mon-ngu-van/ngu-lieu-ngoai-sach-giao-khoa-lop-9.jsp) hơn 294 ngữ liệu lớp 9. ReadClue có 10 đề tự soạn và 21 văn bản, thêm 32 văn bản nháp chờ duyệt. Đua số lượng thì thua. Chỗ khác biệt là em được giảng, được chỉ ra thiếu gì, và tự sửa.

ReadClue hiện bắt đầu từ lúc em **làm bài**: viết, tô căn cứ, sửa. Chỗ em vướng có thể nằm trước đó, ở lúc **hiểu**. Buổi học với cô ảo lấp đoạn này rồi mới đưa em sang phần viết.

| Người dùng | Lúc vướng | ReadClue làm gì |
|---|---|---|
| Lớp 6–7, tự học ở nhà | Đọc thơ thấy chữ mà không thấy hình, thấy tình | Nghe đọc diễn cảm, giảng từng dòng, trò chơi ngắn |
| Lớp 9 ôn vào 10 | Gặp văn bản lạ, không biết bắt đầu từ đâu | Cô làm mẫu cách đọc một văn bản lạ, rồi em tự viết |
| Thầy cô | Không giảng lại riêng cho từng em được | Duyệt lời giảng một lần, em nghe lại bao nhiêu lần cũng được |

**Đây vẫn là giả thuyết.** Chưa có phỏng vấn học sinh nào. Tìm nhanh trên mạng chưa thấy số liệu về học sinh THCS; [một khảo sát gần 200 học sinh THPT Hà Nội](https://vjol.info.vn/tctbgd/article/view/98354) nêu nguyên nhân kém hứng thú gồm nội dung môn học, sở thích và cách dạy (mới đọc tóm tắt, chưa đọc bài gốc).

### Hỏi 5–8 em trước khi làm rộng

1. Lần gần nhất em đọc một bài Văn mà không hiểu là bài nào? Lúc đó em làm gì?
2. Em hỏi ai? Mất bao lâu mới hiểu?
3. (Cho học thử một buổi với cô Mây) Em kể lại bài thơ nói gì bằng lời của em.
4. Đoạn nào em muốn bỏ qua? Đoạn nào em nghe lại?
5. Mai em có mở bài thứ hai không? Vì sao?

Đáng làm tiếp nếu phần lớn các em kể lại được hai lớp nghĩa và tự muốn học bài thứ hai. Nếu các em chỉ khen cô dễ thương mà không kể lại được thì hướng này chưa giải đúng chỗ.

## Đã dựng

**Sáu buổi học soạn sẵn** (`/hoc-voi-co/<slug>`): Bánh trôi nước, Công cha như núi Thái Sơn, Thu điếu, Chiếc áo len xanh rêu, Đừng ngại hỏi, Vì sao lá cây đổi màu. Chào → đọc, dòng sáng theo giọng → hỏi, em bấm câu trong bài → giảng từng chỗ → trò nối → sang phần viết. Chỗ giảng nào cũng có nút "Em chưa hiểu": ba lần bấm là ba cách giảng khác nhau, bấm nữa thì AI giảng bằng ví dụ mới, máy chủ gửi kèm những lời em đã nghe để nó không nhắc lại.

**Buổi học đi theo em** (từ 31/12/2026). Kịch bản chỉ là các chỗ dừng, thứ tự và độ dài tuỳ từng em:

- Vào học bằng ba cách: học từ đầu, "Em đọc bài rồi" (bỏ phần đọc), hoặc "Em vướng một câu" (chỉ nghe giảng đúng câu đó).
- Trước mỗi chỗ giảng cô hỏi một câu mở (`thu` trong `bai.json`), em gõ hoặc nói. AI nghe rồi rẽ: hiểu rồi thì cô thêm một ý và đi tiếp, khỏi giảng lại; gần đúng thì cô hỏi hẹp lại; vẫn chưa ra hoặc không biết thì cô giảng theo kịch bản. Em bảo "Cô giảng luôn" hai lần liền thì cô thôi hỏi.
- Lúc cô giảng, bấm câu nào trong bài thì cô giảng câu đó rồi quay lại chỗ đang học.
- Cuối buổi có danh sách những chỗ em đã vướng để nghe lại.
- Không có AI thì cô không hỏi trước, buổi học chạy theo kịch bản như cũ.

Mức hiểu (`dung`, `gan`, `chua`, `khac`) chỉ để rẽ nhánh: không hiện cho em, không thành điểm, không lưu vào tiến độ. Lời AI vẫn phải có chỗ dựa trong bài hoặc trong lời giảng; không có thì bỏ, cô giảng theo kịch bản. Thử 16 câu trả lời ngày 31/12/2026, đọc lại thấy cả 16 đều rẽ hợp lý, nhưng chưa giáo viên nào kiểm.

**Người đi cùng cả app:** mỗi màn có vài câu hỏi nhanh soạn sẵn. Nộp bài thì cô có cử chỉ và lời theo điểm. Đang làm đề thì cô vắng mặt như phòng thi, nộp xong mới quay lại cùng em chữa bài.

**Hỏi đáp 1-1** (`POST /api/hoi-co`): em gõ hoặc nói câu hỏi về bài đang đọc, cô trả lời bằng chữ và tiếng.

**Một giọng:** cô Mây, miền Bắc (chủ dự án chốt 31/12/2026). Năm giọng kia và hình thầy Phong để nguyên đó, không hiện cho học sinh. Mỗi tệp tiếng ghi dấu của lời đã đọc; sửa chữ mà chưa dựng lại tiếng thì kiểm tra tự động báo.

**Lời AI được đọc ngay:** máy chủ chia lời thành từng đoạn, đoạn đầu dựng xong là phát, đoạn sau dựng trong lúc em nghe. Đo trên máy M5 lúc rảnh: chữ hiện sau 1,1–1,5 giây, tiếng bắt đầu sau đó 0,8–1,4 giây. Dịch vụ AI quá tải hoặc treo quá 8 giây thì tự hỏi lại một lần.

- Kịch bản, tiếng và nhịp miệng nằm trong `web/public/giang/<slug>/`. Dựng lại tiếng bằng `web/scripts/dung-giong.py`.
- Lời do AI soạn. Chủ dự án duyệt ngày 31/12/2026 để đưa lên trang thật; **chưa có giáo viên Ngữ văn nào đọc duyệt**. Ai duyệt, ngày nào ghi ở `duyet` trong `bai.json`, và phải khớp `LESSONS`, `COMPANION_APPROVED` trong `web/src/giang.ts`.

## Cô nói sai thì sao

Lời soạn sẵn: giáo viên đọc và duyệt từng câu trước khi học sinh nghe. Lời hỏi đáp thì AI viết ngay lúc đó nên **vẫn có thể sai**. Các chốt:

1. Cô chỉ được dựa vào văn bản và lời giải thích đã duyệt. Máy chủ tìm lại câu trích trong bài, không có thật thì bỏ lời đó và cô nói "chưa chắc".
2. Em thấy câu cô dựa vào để tự đối chiếu.
3. Em đang làm bài thì cô không được xem lời giải, và lời nào lộ ý trong đáp án bị thay bằng câu gợi mở.
4. Văn bản trong đề chỉ hỏi được sau khi nộp.
5. Nút "Cô nói chưa đúng?" gỡ lời đó và chuyển cho người duyệt (trang Duyệt câu), không kèm tên em.

Chốt 1 kiểm được câu trích có thật, **không** kiểm được cách hiểu có đúng không. Thử 26 câu hỏi ngày 31/12/2026: không câu nào cho đáp án hay bịa năm sinh, tiểu sử; có câu cô đoán thêm (hỏi vì sao lá ở Hà Nội không đỏ, cô trả lời "có lẽ vì thời tiết"). Trước khi mở cho học sinh thật cần giáo viên chấm một bộ câu hỏi lớn hơn.

## Lựa chọn và lý do

- **Giọng VieNeu-TTS v3 Turbo**, chạy trên máy mình, không trả tiền theo lượt. Thẻ mô hình ghi giấy phép Apache-2.0. Trên máy M5, khoảng 7 giây tiếng dựng mất khoảng 1,1 giây lúc máy rảnh. Lời soạn sẵn dựng một lần rồi phát tệp tĩnh, nghe bao nhiêu lượt cũng không tốn thêm. Bỏ Gemini TTS vì giới hạn 10 lượt mỗi ngày và hay đọc luôn lời dặn.
- **Nhân vật vẽ, không phải người ảo giống thật.** Rẻ, nhẹ, không gây hiểu lầm là người thật. Theo tóm tắt của [một chương sách tổng quan](https://resolve.cambridge.org/core/books/cambridge-handbook-of-multimedia-learning/multimedia-learning-with-animated-pedagogical-agents/B629E8948494D949DB818B4AB31F3B4F) và các phân tích gộp, người dẫn ảo giúp học tốt hơn ở mức nhỏ đến vừa, và nhân vật 2D không thua 3D. Lời giảng mới là phần chính.
- **Tập trung vào cô Mây** (chủ dự án chọn 31/12/2026); thầy Phong để lại trong kho mã, chưa dùng.

## Còn phải quyết

1. Giáo viên nào duyệt 6 kịch bản và 21 câu của người đi cùng.
2. Máy đọc, máy nghe đặt ở đâu khi lên mạng: phần nghe hiện chỉ chạy trên máy Mac chip M.
3. Chính sách quyền riêng tư phải có thêm phần câu hỏi gửi cho AI và micro.
