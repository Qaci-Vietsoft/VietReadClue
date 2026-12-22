# Proposal

## Why

Vòng học ReadClue kết thúc ở bước 8 "Báo cáo tiến bộ" (docs/use-cases.md, UC-08), nhưng hiện chưa có gì cho phụ huynh: bảng lớp chỉ là ma trận % cho giáo viên. Demo cuối tuần 3 (roadmap D5) cần GV mở được một báo cáo riêng cho từng học sinh, và đợt thử nghiệm F (phép đo E4) cần chính báo cáo này để gửi kèm câu hỏi giá. Ba nguồn dữ liệu báo cáo dựa vào (điểm lần đầu đề thi thử T31, phán định từng ý GV đã kiểm T33, kỹ năng × thể loại T34) hội tụ ở đợt 3, nên đây là lúc làm.

## What Changes

- Từ bảng lớp, GV mở **báo cáo tuần của một học sinh**, chỉ gồm dữ liệu của em đó trong tuần lịch đã chọn.
- Báo cáo hiện **điểm Đọc hiểu ước tính** của lần làm đầu trên đề thi thử, theo thang của đề (Hà Nội 2026: /4), tính từ phán định từng ý sau khi GV kiểm; điểm sau sửa ghi riêng; luôn kèm câu "ước tính trên bài đã làm, không dự báo điểm thi thật".
- Báo cáo nêu **một kỹ năng yếu nhất** kèm thể loại, số câu quan sát, một ví dụ ý còn thiếu (diễn đạt bằng gợi ý của ý, không lộ từ khoá hay đáp án) và số câu tự bổ sung đúng sau gợi ý.
- Báo cáo đề xuất **một việc tuần tới**: một bài luyện đã duyệt đúng thể loại yếu kèm một thao tác đọc cụ thể; GV đổi được bài đề xuất.
- Thiếu dữ liệu thì ghi **"chưa đủ bài để nhận xét"**, không suy đoán.
- **GV kiểm trước khi gửi**: báo cáo có trạng thái nháp → đã kiểm → đã gửi; khi đánh dấu đã kiểm, nội dung được chốt lại để bản gửi đúng bản đã kiểm.
- **Chỉ gửi qua kênh PH đã đồng ý** (ghi trong hồ sơ đồng ý của `platform/parental-consent`, change `prepare-pilot`); P0 gửi thủ công (GV chép nội dung), app ghi kênh và thời điểm gửi. Trước khi có hồ sơ đồng ý, nút gửi bị khoá.
- **Không yêu cầu mua để xem**: báo cáo không có tường phí; lời mời đặt trước giá (nếu có, do `prepare-pilot` thêm) tách riêng và không chặn nội dung.
- Báo cáo bị xoá cùng học sinh khi GV xoá HS khỏi lớp hoặc PH rút đồng ý.

## Capabilities

### New Capabilities
- `classroom/parent-report`: báo cáo tuần tối thiểu cho phụ huynh do GV mở từ bảng lớp, kiểm rồi gửi riêng; gồm điểm ước tính lần đầu trên đề thi thử, kỹ năng yếu nhất có bằng chứng, một việc tuần tới, quy tắc thiếu dữ liệu, kênh gửi đã đồng ý và không tường phí.

### Modified Capabilities
- (không có: không đổi requirement nào của `classroom/gradebook`, `practice/mock-exam` hay `adaptive/learner-progress`; chỉ đọc dữ liệu các capability đó tạo ra)

## Impact

- Máy chủ: route mới trong `server/crates/readclue-server/src/routes/` (tệp `parent_report.rs`), mô-đun tính báo cáo `report.rs`; migration `server/migrations/0008_parent_reports.sql` (bảng lưu báo cáo đã kiểm/đã gửi).
- Web: trang mới `web/src/pages/ParentReport.tsx`, nút "Báo cáo PH" trên hàng học sinh ở bảng lớp (`pages/Teacher.tsx`), hàm gọi trong `web/src/api.ts`.
- Phụ thuộc giao diện dữ liệu: điểm lần đầu/lần sửa và thang điểm đề thi thử (T31 `add-mock-exam`), phán định từng ý trước/sau GV kiểm (T33 `add-class-grading-review`), điểm lần đầu từng câu bài luyện (T26 `add-revise-loop`), tài khoản GV sở hữu lớp và xoá HS (T27 `add-teacher-accounts`), kênh nhận báo cáo trong hồ sơ đồng ý (T29 `prepare-pilot`).
- Không gọi mô hình ngôn ngữ: báo cáo dựng từ số liệu theo mẫu câu, không gửi bài làm ra ngoài.
