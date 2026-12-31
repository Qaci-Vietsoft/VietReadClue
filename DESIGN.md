---
name: ReadClue
description: App luyện đọc hiểu cho học sinh lớp 6–9, nền trắng ánh tím, thẻ trắng bo tròn, mỗi thể loại một ô màu
colors:
  primary: "#6236ea"
  primary-hover: "#5026d0"
  accent: "#5a2fe0"
  tint: "#ede9ff"
  hero-from: "#7a55f7"
  hero-to: "#4a27c9"
  evidence-yellow: "#ffe45c"
  hint-orange: "#d2660a"
  genre-tho: "#b3225f"
  genre-truyen: "#1560b0"
  genre-nghi-luan: "#a84a06"
  genre-thong-tin: "#08705a"
  page: "#f6f5fd"
  card: "#ffffff"
  ink: "#1b1648"
  body: "#403b66"
  muted: "#625d84"
  rule-line: "#e9e6f6"
  field-line: "#8d87ad"
  ok-ink: "#0b6444"
  mid-ink: "#14509c"
  wait-ink: "#854506"
  bad-ink: "#a81c34"
typography:
  display:
    fontFamily: "Plus Jakarta Sans, Be Vietnam Pro, sans-serif"
    fontSize: "1.875rem"
    fontWeight: 800
    lineHeight: 1.3
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Plus Jakarta Sans, Be Vietnam Pro, sans-serif"
    fontSize: "1.1875rem"
    fontWeight: 700
    lineHeight: 1.3
  body:
    fontFamily: "Be Vietnam Pro, -apple-system, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
  reading:
    fontFamily: "Source Serif 4, Georgia, serif"
    fontWeight: 400
rounded:
  sm: "12px"
  button: "14px"
  card: "20px"
  hero: "26px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.card}"
    rounded: "{rounded.button}"
  card:
    backgroundColor: "{colors.card}"
    rounded: "{rounded.card}"
    padding: "1.5rem"
---

# Design System: ReadClue

## Overview

Hướng này theo sáu ảnh mẫu chủ dự án chọn ngày 31/12/2026 (các app học trực tuyến tông tím): nền trắng ánh tím, thẻ trắng bo tròn có bóng nhẹ, một thẻ tím cho việc chính, ô màu rực có biểu tượng, vòng tròn và cột tiến độ, thanh mục nổi trên điện thoại.

**Key Characteristics:**
- Mỗi màn có nhiều nhất một thẻ tím lớn, đó là việc em nên làm tiếp.
- Màu rực gắn với thể loại hoặc lối vào, luôn đi cùng chữ.
- Mọi con số là dữ liệu thật của em. Chưa có dữ liệu thì nói là chưa có.
- Học sinh trả lời bằng cách viết.

## Colors

Giá trị nền tối nằm trong `web/src/styles.css`, cùng tên biến. Nền tối khai báo hai lần (theo lựa chọn của em và theo máy); sửa một chỗ thì sửa cả hai.

- **Tím** (`--ui-primary`, `--ui-accent`, `--hero`): việc chính, chỗ bấm được, mục đang chọn, câu em tô (`--rc-pick`). Chữ trắng trên tím dùng `--hero` hoặc `--hero-flat`, vì `--ui-primary` ở nền tối quá sáng cho chữ trắng.
- **Vàng căn cứ** (#ffe45c, `--rc-evidence`): chỉ nằm sau câu là căn cứ. Hình minh hoạ có một dòng vàng vì nó vẽ đúng việc đó.
- **Cam gợi ý** (`--rc-hint`): viền chỗ gợi ý chỉ tới.
- **Bốn thể loại** (`--g-*`): thơ hồng, truyện xanh dương, nghị luận cam, thông tin xanh ngọc. Mỗi thể loại có màu chữ (≥ 4.5:1 trên thẻ), cặp màu cho ô đặc và nền nhạt. Phần tử mang `data-genre` thì con của nó dùng `--g-fg`, `--g-a`, `--g-b`, `--g-bg`. Đề dùng `data-genre="de"` (tím).

**The Evidence Rule.** Thấy vàng căn cứ thì phải có một câu trong văn bản nằm trên đó. Không dùng nó cho nút, nhãn, nền hay lời khen.

**The One Scale Rule.** Điểm phần trăm đi qua `scoreTone`: từ 80% xanh lá, 60–79% xanh dương, dưới 60% cam. Điểm không bao giờ màu đỏ; đỏ dành cho lỗi, quá hạn, việc xoá và số đếm câu đến hạn.

## Typography

**Tiêu đề:** Plus Jakarta Sans 700–800. **Giao diện:** Be Vietnam Pro. **Văn bản đọc:** Source Serif 4.

Chữ có chân chỉ dành cho lời của tác phẩm. Bộ chữ mới phải thử với "nổi, chiếc, trễ, thẫm, Ổ Ễ Ẩ" trước khi dùng.

- **h1** (1.875rem): tên trang, mỗi trang đúng một. **h2** (1.1875rem): phần trong trang. **h3** (1.0625rem): tên trong danh sách.
- **Văn bản đọc:** nhân với cỡ chữ em chọn (85–150%). Văn xuôi căn đều hai lề. Thơ để chữ đứng, cả bài nằm giữa khung với các dòng thẳng mép trái, tên tác giả dưới bài và lệch phải.

## Layout

- **Trang** (`.page`) gồm các **phần** (`components/Sec.tsx`): tiêu đề và ghi chú trên một hàng, nội dung ở dưới. `panel` đặt cả phần vào một thẻ trắng; danh sách bài đã là các thẻ riêng nên không dùng `panel`.
- **Hôm nay:** hai cột (việc chính bên trái, tuần này bên phải), từ 1160px trở xuống còn một cột.
- **Màn luyện và làm đề:** văn bản bên trái, câu hỏi bên phải; từ 1060px trở xuống còn một cột. Đang đọc thì không để dải trống bên cạnh văn bản.
- **Điện thoại (từ 760px trở xuống):** thanh mục nổi dưới đáy, ẩn khi đang luyện hoặc làm đề. Câu hỏi nằm trong ngăn kéo mở nửa màn và chỉ hiện câu đang làm.

## Elevation & Shapes

Thẻ có bóng tím nhạt (`--ui-shadow`), thẻ tím có bóng đậm hơn (`--ui-shadow-hero`), thứ nổi trên nội dung dùng `--ui-float`. Không đặt thẻ có bóng trong thẻ có bóng. Góc 20px cho thẻ, 26px cho thẻ tím, 14px cho nút, 12px cho ô nhập, tròn hẳn cho nút lọc, ô tìm và nhãn trạng thái.

## Components

- **Nút:** một nút chính (tím) mỗi vùng, cao ít nhất 44px khi chạm. Nút phụ có viền; xoá là chữ đỏ.
- **Thẻ tím** (`.opener`, `components/Books.tsx`): bài được mời làm, có tên bài và lời mở đầu thật của văn bản. Hình chồng sách và kính lúp ẩn trên điện thoại.
- **Thẻ bài** (`.course`, `components/PassageRow.tsx`): mảng màu thể loại, tên bài, thể loại và lớp, câu mở đầu, thước điểm nếu đã làm.
- **Em nói thử** (`components/SayBox.tsx`, `pages/LiveLesson.tsx`): trước khi giảng, cô hỏi và ô viết nằm ngay dưới lời cô; câu hỏi đứng yên trong lúc em viết. Không hiện mức hiểu, không chấm điểm.
- **Về ReadClue** (`pages/About.tsx`): phần giới thiệu ở trang riêng, mở từ thanh bên; điện thoại mở từ cuối trang.
- **Tranh bài** (`components/Scene.tsx`, `components/scenes.tsx`): tranh phẳng tự vẽ theo nội dung từng bài, dùng ở thẻ buổi học và bìa trong danh sách bài; bài chưa có tranh riêng dùng tranh thể loại. Không đặt chữ lên tranh, không dùng ảnh mẫu của nơi khác.
- **Câu thơ hôm nay** (`components/VerseCard.tsx`): hai câu mở đầu của một bài thơ có trong thư viện, mỗi ngày một bài. Chỉ thơ của tác giả thật và ca dao; khổ thơ nằm giữa, tên bài và tác giả bên phải.
- **Vòng tròn** (`components/Ring.tsx`): mục tiêu tuần và điểm chung; con số luôn nằm giữa vòng.
- **Cột điểm** (`.columns`): tám bài gần nhất, ghi số trên cột và ngày ở dưới.
- **Ô viết** (`components/AnswerBox.tsx`): lúc đầu cao một dòng, giãn dần theo bài em viết. Câu hỏi của ReadClue đều là tự luận. Câu chọn đáp án chỉ còn ở bài nộp cũ và ở đề thật đã công bố có dạng câu đó.
- **Thẻ điểm** (`.mark-box`): ô tím ghi điểm (số chạy từ 0 lên trong khoảng một giây), cô đứng cạnh, bên cạnh là nhận xét và lời nhắc điểm chỉ là ước tính.
- **Căn cứ em đã tô** (`components/EvidenceNote.tsx`): trích chính câu đó, không gọi câu văn bằng số thứ tự.
- **Văn bản có dấu** (`components/PassageView.tsx`): em tô là nền tím nhạt và gạch chân tím, căn cứ là nền vàng, gợi ý là viền cam. Cả bài là một điểm dừng Tab, mũi tên chuyển từng câu.
- **Cô Mây, thầy Phong** (`components/Teacher.tsx`): thầy cô ảo vẽ phẳng bằng SVG của mình, không giả người thật. Mỗi tư thế chỉ đổi góc vai và khuỷu nên cử chỉ chuyển liền nhau: đọc, chỉ bảng, hỏi, nảy ý, khen, và nghiêng đầu động viên khi em chưa đúng (không cau mày, không chê). Miệng mở theo tiếng nói. Mắt nhìn theo con trỏ, chỗ chạm và ô em đang viết (`gaze.ts`). Cả web dùng một người, một giọng: cô Mây miền Bắc. Hình thầy Phong và các giọng khác vẫn còn trong kho mã, không hiện ra (`CHOOSE_VOICE` trong `voices.ts`).
- **Cô chữa trong bài** (`components/CoGiang.tsx`, `chuaBai.ts`, `components/PenRing.tsx`): nhà của cô là cuối thanh bên. Có câu cần chỉ thì cô đi ra, đứng ngay cạnh câu đó, chỉ que, vòng bút khoanh hiện ra, cô nói bằng bong bóng ở miệng (một lần một câu ngắn, có "Tiếp" và nút tiếng). Nói xong cô đứng lại một nhịp rồi về thanh bên, bài đọc trống lại; nút "Chỉ lại cho em" gọi cô ra lần nữa. Bài không chừa lề cho cô. Cô được đứng lên dòng không liên quan, không bao giờ che chỗ đang khoanh. Chưa có gì để chỉ thì cô nói luôn từ thanh bên. Trong một bài hay một đề, lời chung (mở đầu, câu dẫn, cách làm từng dạng) chỉ nói ở câu đầu tiên cần tới; các câu sau cô chỉ nói phần riêng của câu đó, và im cho tới khi em chọn gợi ý (`brief`). Câu em làm đúng, kể cả nhờ sửa: cô chỉ khen một lời từ thanh bên, không ra khoanh, không giảng; lời giải gấp lại ở thẻ câu. Câu chưa đúng: cuối lời giải có nút "Chưa hiểu" ở bong bóng và ở thẻ câu, bấm thì cô nói cách khác lấy từ kho dùng chung (`useExplain.ts`, `routes/explain.rs`), lời soạn sẵn phải duyệt ở `/duyet`, thẻ Lời giải của cô; lời đang nghe chép lại ở thẻ câu. Thanh bên thu gọn: cô là khuôn mặt trong ô tròn, đi vắng thì ô đó là biểu tượng hỏi; lời cô vẫn ghi ở thẻ câu. Điện thoại: cô đứng ngay trên dòng đang chỉ. Máy đặt giảm chuyển động thì cô đổi chỗ ngay, không đi.
- **Theo sách Ngữ văn** (`pages/Textbook.tsx`): tác phẩm xếp theo bài trong sách. Tác phẩm hết hạn bản quyền thì mở bài đọc; tác phẩm còn bản quyền chỉ có tên và câu hỏi định hướng, em đọc trong sách của mình.
- **Canh lề**, áp dụng cho mọi trang:
  - Thơ: từng dòng căn giữa, nhan đề của bài thơ cũng căn giữa; tên tác giả ở cuối, lệch phải.
  - Đoạn văn (bài đọc văn xuôi, chính sách, lời cô từ hai câu trở lên): căn đều hai lề, dòng cuối thẳng trái. Câu luôn nối câu thành đoạn như bản in, kể cả ở trang học với cô; không tách mỗi câu một dòng.
  - Cột hẹp (thẻ, bong bóng lời cô trên điện thoại, chú thích): thẳng lề trái, vì căn đều sẽ hở chữ.
  - Tiêu đề, câu hỏi, câu trả lời của em, danh sách: thẳng lề trái. Số trong bảng và thời lượng: lệch phải.
  - Lời chào một câu, chữ trên nút, số điểm lớn: căn giữa.
- **Người đi cùng** (`companion.tsx`, `components/Companion.tsx`): đứng cuối thanh bên, trên điện thoại là nút "Hỏi cô" ở thanh trên. Khung hỏi không được che bài hay ô trả lời: máy tính thì khung thay chỗ thanh bên và nội dung dồn sang phải; điện thoại thì nằm nửa trên, em chạm vào ô trả lời là tự đóng. AI trả lời xong là cô đọc luôn, có nút tắt tiếng. Cùng một câu hỏi không nhận lại cùng một lời: có vài cách nói soạn sẵn, hết thì AI trả lời theo bài đang đọc. Vắng mặt lúc đang làm đề. Không tự nói cho tới khi em mở khung lần đầu. Mỗi trang chỉ một hình thầy cô: trang đã có cô ở giữa thì thanh bên chỉ còn nút.
- **Chú thích** (`components/Tip.tsx`): lời giải thích dài gom vào nút chữ i cạnh tiêu đề hoặc cuối dòng; rê chuột, bấm hoặc Tab tới thì hiện, Esc thì đóng. Trên trang chỉ để một câu ngắn. Cảnh báo, lỗi, điều phải biết trước khi bấm (xoá, đồng ý, đồng hồ đề) vẫn viết thẳng ra.
- **Thẻ chào có cô** (`components/MissionCard.tsx`): cô đứng trong thẻ tím ở trang Hôm nay. Sau lưng cô là góc lớp có cửa sổ, trời ngoài cửa sổ đổi theo giờ trên máy (sáng, chiều, tối); điện thoại thì bỏ góc lớp.
- **Thẻ buổi học** (`.lesson`): phủ màu thể loại, nút phát tròn trắng; điện thoại thì vuốt ngang.
- **Lịch học** (`components/MonthCard.tsx`): lịch tháng tô ngày có làm bài hoặc ôn câu, ba độ đậm theo số lượt thật.
- **Buổi học** (`pages/LiveLesson.tsx`): lời cô luôn hiện trọn bằng chữ. Tên bước nghĩ đứng trên lời cô, "Đường suy nghĩ của em" trên bảng nối các bước bằng một vạch. Nền vàng chỉ tô chữ em đã tìm ra. Điện thoại và màn thấp: cô thu nhỏ cạnh lời nói; lúc bấm câu thì lời cô ở yên phía trên, bài cuộn bên dưới. Chuyển động nào cũng phải nói một điều: dòng đang đọc, câu vừa chọn, cặp vừa nối.
- **Thanh bên:** trắng, mục đang mở nền tím nhạt, thu gọn được còn biểu tượng. Mục giáo viên chỉ hiện trên máy đã đăng nhập, có khoá, hoặc đang mở trang giáo viên.

## Quyết định

- **31/12/2026:** bỏ hướng "Vở Ngữ văn" (bìa xanh, lề đỏ, dòng kẻ) vì chủ dự án thấy xấu, chuyển sang hướng theo ảnh mẫu. Màu tím nay trùng với VietNotion, chủ dự án chọn như vậy.
- **Không làm theo ảnh mẫu:** tên và ảnh đại diện của học sinh, chuông thông báo, huy hiệu, bảng xếp hạng. ReadClue không có dữ liệu đó và không hỏi tên học sinh.
- **Kiểm tra đầu vào:** em được bỏ qua câu chưa biết. Câu bỏ qua tính là chưa đạt và không gửi lên máy chủ.
- **Kho đề trống** thì nói là chưa có đề, không hiện bộ lọc.

## Do's and Don'ts

- **Do** kèm chữ với mọi màu trạng thái, thể loại và biểu tượng.
- **Do** thử ở 320, 390, 820, 1280px và nền tối trước khi đưa lên.
- **Don't** dùng vàng căn cứ để trang trí, hay tô đỏ điểm số.
- **Don't** in nghiêng cả bài thơ.
- **Don't** thêm số liệu, lời khen hay tên trường không có thật.
