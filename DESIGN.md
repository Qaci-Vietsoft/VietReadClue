---
name: ReadClue
description: Trang sách có chú thích, nơi học sinh tô câu làm bằng chứng
colors:
  evidence-yellow: "#f7e27a"
  sun-yellow: "#ffd452"
  pick-blue: "#2563eb"
  pick-blue-soft: "#e3ecfb"
  hint-orange: "#c2680e"
  indigo: "#4338ca"
  indigo-tint: "#ececfb"
  indigo-ink: "#3730a3"
  paper: "#fffaf0"
  paper-line: "#eadfca"
  page: "#f6f6fb"
  surface: "#ffffff"
  ink: "#1d1d1f"
  body: "#3a3a3c"
  muted: "#626267"
  line: "#e0e0e5"
  field-line: "#85858f"
  green-tint: "#e8f5ec"
  green-ink: "#166534"
  amber-tint: "#fdf3dc"
  amber-ink: "#8a4b08"
  red-tint: "#fdecec"
  red-ink: "#991b1b"
typography:
  display:
    fontFamily: "Be Vietnam Pro, -apple-system, sans-serif"
    fontSize: "2.1rem"
    fontWeight: 800
    lineHeight: 1.3
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "Be Vietnam Pro, -apple-system, sans-serif"
    fontSize: "1.75rem"
    fontWeight: 800
    lineHeight: 1.25
  title:
    fontFamily: "Be Vietnam Pro, -apple-system, sans-serif"
    fontSize: "1.2rem"
    fontWeight: 700
    lineHeight: 1.25
  body:
    fontFamily: "Be Vietnam Pro, -apple-system, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.55
  reading:
    fontFamily: "Source Serif 4, Georgia, serif"
    fontSize: "1.125rem"
    fontWeight: 400
    lineHeight: 1.8
  label:
    fontFamily: "Be Vietnam Pro, -apple-system, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 600
rounded:
  sm: "10px"
  md: "14px"
  lg: "20px"
  pill: "999px"
spacing:
  sm: "8px"
  md: "16px"
  lg: "20px"
components:
  button-primary:
    backgroundColor: "{colors.indigo}"
    textColor: "{colors.surface}"
    rounded: "{rounded.sm}"
    padding: "0.55rem 1rem"
    height: "44px"
  reader:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.reading}"
    rounded: "{rounded.md}"
    padding: "1.25rem"
  choice:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.sm}"
    padding: "0.7rem 0.9rem"
  chip-good:
    backgroundColor: "{colors.green-tint}"
    textColor: "{colors.green-ink}"
    rounded: "{rounded.pill}"
  chip-mid:
    backgroundColor: "{colors.indigo-tint}"
    textColor: "{colors.indigo-ink}"
    rounded: "{rounded.pill}"
  chip-low:
    backgroundColor: "{colors.amber-tint}"
    textColor: "{colors.amber-ink}"
    rounded: "{rounded.pill}"
---

# Design System: ReadClue

## Overview

**Creative North Star: "Trang sách có chú thích"**

Văn bản là nhân vật chính: giấy ấm, chữ có chân, một cột vừa tầm mắt. Dấu của học sinh nằm ngay trên chữ, như bút dạ trên trang sách. Mọi thứ còn lại (nút, câu hỏi, menu) là đồ dùng đặt cạnh trang, nền trắng, chữ không chân, càng lặng càng tốt.

Màu tô vàng là dấu riêng của ReadClue vì nó là đúng việc em làm trong mỗi bài. "Mực tím" là hướng của VietNotion, không mang sang đây.

**Key Characteristics:**
- Giấy ấm cho bài đọc, nền trắng cho công cụ.
- Vàng nghĩa là bằng chứng.
- Chữ thường ngày thay cho nhãn và bảng số.
- Không nền chuyển màu, kính mờ, khung máy giả hay hiệu ứng hiện dần.

## Colors

Mực, giấy, một màu chàm để bấm, và một màu vàng để chỉ vào chữ. Giá trị nền tối nằm trong `web/src/styles.css`, cùng tên biến.

### Primary
- **Chàm** (#4338ca): nút chính, liên kết, mục đang chọn, vòng tiêu điểm.

### Secondary
- **Vàng căn cứ** (#f7e27a): chỉ nằm sau câu là căn cứ đúng.
- **Vàng nắng** (#ffd452): vàng của logo. Dùng cho nét bút trong tiêu đề, lời khen, ngày đã học, số câu đến lượt.

### Tertiary
- **Xanh em tô** (#2563eb, nền #e3ecfb): phần em tự tô và câu hỏi đang làm.
- **Cam gợi ý** (#c2680e): viền chỗ gợi ý chỉ tới.

### Neutral
- **Giấy** (#fffaf0, đường kẻ #eadfca): mọi khung văn bản đọc.
- **Nền trang** (#f6f6fb), **mặt thẻ** (#ffffff), **mực** (#1d1d1f), **chữ thân** (#3a3a3c), **chữ phụ** (#626267).
- **Viền ô** (#85858f): ô nhập, đáp án, ô chọn. Đường kẻ trang trí dùng #e0e0e5.

### Named Rules
**The Evidence Rule.** Vàng căn cứ không làm nền thẻ, nút hay nhãn. Thấy nó thì phải có một câu trong văn bản nằm trên đó.

**The One Scale Rule.** Điểm phần trăm chỉ có một thang (`scoreTone`): từ 80% xanh lá, 60–79% chàm nhạt, dưới 60% vàng cam. Điểm không bao giờ màu đỏ; đỏ dành cho lựa chọn sai, lỗi, quá hạn và việc xoá.

## Typography

**Display / Body Font:** Be Vietnam Pro. **Reading Font:** Source Serif 4.

Hai giọng rõ ràng: chữ có chân là tác phẩm, chữ không chân là ReadClue. Bộ chữ mới phải thử với "nổi, chiếc, trễ, thẫm, Ổ Ễ Ẩ" trước khi dùng; Literata đã bị loại vì dấu chồng dính vào nhau.

### Hierarchy
- **Display** (800, 2.1rem; điện thoại 1.5rem): chỉ ở màn giới thiệu lần đầu.
- **Headline** (800, 1.75rem; điện thoại 1.35rem): tên trang, mỗi trang đúng một `h1`.
- **Title** (700, 1.2rem): phần trong trang.
- **Reading** (400, 1.125rem, dòng 1.8, dòng dài tối đa khoảng 42rem, phần dư chia đều hai lề): văn bản đọc, nhân với cỡ chữ em chọn. Văn xuôi căn đều hai lề. Thơ để chữ đứng, cả bài nằm giữa khung (các dòng thẳng mép trái), tên tác giả dưới bài và lệch phải.
- **Body** (400, 1rem; điện thoại 0.9375rem) và **Label** (600, 0.875rem).

## Layout

- Máy tính: thanh bên 248px (thu còn 64px), nội dung tối đa 1120px. Màn luyện và làm đề dùng hết bề ngang, hai cột, kéo được.
- Từ 1060px trở xuống: một cột. Từ 760px trở xuống: thanh trên và thanh mục dưới đáy.
- Đang luyện, làm đề hoặc mở app lần đầu trên điện thoại: ẩn thanh mục dưới. Làm đề ẩn cả thanh trên; chỉ còn một thanh có lối ra, tên đề, đồng hồ và một thanh số câu với nút Nộp bài.
- Danh sách có nút hành động dùng hàng co giãn, không dùng bảng, để nút không trôi khỏi màn điện thoại.

## Elevation & Depth

Gần như phẳng. Thẻ có một bóng rất nhẹ (`0 1px 2px rgb(0 0 0 / 4%), 0 8px 24px rgb(0 0 0 / 6%)`); nền tối không có bóng. Thứ bậc đến từ nền giấy và nền trắng, không phải từ bóng đậm hơn.

## Shapes

Góc bo 14px cho thẻ, 10px cho nút và ô nhập, 20px cho ngăn kéo, tròn hẳn cho nhãn. Vệt tô trên chữ bo 4px.

## Components

### Buttons
Một nút chính màu chàm mỗi vùng. Cao 44px (loại nhỏ 38px trên máy tính, 44px khi chạm). Xoá là chữ đỏ không viền, chỉ có nền đỏ nhạt khi rê.

### Chips
Chỉ cho điều cần liếc nhanh: thể loại, mức, trạng thái, điểm. Từ ba nhãn trở lên thì cân nhắc viết thành một câu.

### Cards / Containers
Nền trắng, viền mảnh, đệm 1.25rem (điện thoại 0.875rem). Không lồng thẻ trong thẻ.

### Inputs / Choices
Viền #85858f, ô đang chọn viền chàm và nền chàm nhạt. Nhóm đáp án là một điểm dừng Tab; mũi tên chỉ chuyển tiêu điểm, Enter hoặc phím cách mới chọn.

### Tabs
`components/Tabs.tsx`: gạch chân chàm, mũi tên trái/phải đổi thẻ.

### Navigation
Học sinh thấy mục của học sinh và một dòng "Dành cho thầy cô". Mục giáo viên chỉ hiện trên máy đã đăng nhập, có khoá, hoặc đang mở trang giáo viên.

### Văn bản có dấu (signature)
`components/PassageView.tsx`. Em tô: nền xanh nhạt và gạch chân xanh. Căn cứ đúng: nền vàng. Gợi ý: viền cam. Cả bài là một điểm dừng Tab, mũi tên chuyển từng câu.

### Thử một câu (signature)
`components/Welcome.tsx`. Người mới bấm một câu thơ và thấy ngay vệt vàng; không chấm điểm, không lưu.

## Do's and Don'ts

### Do:
- **Do** dùng Source Serif 4 cho văn bản đọc và chỉ cho văn bản đọc.
- **Do** đi qua `scoreTone` khi tô màu một điểm phần trăm.
- **Do** kèm chữ với mọi màu trạng thái.
- **Do** thử ở 320, 390, 820 và 1280px trước khi đưa lên.

### Don't:
- **Don't** dùng vàng căn cứ để trang trí.
- **Don't** tô đỏ điểm số của học sinh.
- **Don't** in nghiêng cả bài thơ.
- **Don't** thêm số liệu, lời khen hay tên trường không có thật vào phần giới thiệu.
- **Don't** đưa nền mạng lưới, khung laptop, thẻ nổi hay hiệu ứng hiện dần vào ReadClue.
