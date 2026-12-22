# Proposal

## Why

Bảng điểm hiện chỉ là ma trận % kỹ năng × thể loại: giáo viên không biết ngay ai chưa nộp, ai đang tụt, lớp yếu nhất ở đâu, và không sửa được điểm khi AI chấm sai. UC-06 cần giáo viên đối chiếu từng ý AI chấm với lời học sinh, sửa điểm, lọc nhóm cần chú ý mà ít phải chấm lại; thử nghiệm cần số liệu cho E1 (phút từ bài nộp đầu đến duyệt xong) và E2 (tỉ lệ ý giáo viên sửa). Roadmap D3; T30 (báo cáo phụ huynh) mở báo cáo từ màn này và dùng điểm đã được giáo viên kiểm.

## What Changes

- Thẻ tổng quan "ai cần chú ý" đầu bảng điểm: kỹ năng × thể loại yếu nhất của lớp (có ngưỡng số câu tối thiểu), học sinh chưa nộp bài giao, học sinh tụt điểm.
- Lọc bảng điểm, danh sách bài làm và thẻ tổng quan theo một bài giao.
- Chi tiết bài làm hiện từng ý rubric với phán định AI (`dat`), cụm `trich` tô trong câu trả lời, cách chấm (`rule`/`model`), điểm lần đầu và lần sửa.
- Giáo viên sửa phán định đạt/không đạt của từng ý; điểm câu và điểm bài tính lại theo trọng số ý, thay điểm AI ở mọi thống kê, còn điểm và phán định AI ban đầu được giữ để đối chiếu.
- Giáo viên xác nhận "đã kiểm" từng bài và "duyệt xong" từng bài giao; hệ thống ghi phút từ bài nộp đầu đến duyệt xong (E1), tỉ lệ ý sửa và độ phủ kiểm, tách chấm từ khoá (E2).
- Xuất CSV bảng điểm (theo lớp hoặc theo bài giao), chỉ có biệt danh.
- Phân quyền bảng điểm chuyển từ khoá giáo viên sang phiên tài khoản (theo T27).

## Capabilities

### New Capabilities

(không có)

### Modified Capabilities

- `classroom/gradebook`: bảng điểm dùng điểm lần đầu đã kiểm; chi tiết bài làm theo từng ý và hai lần làm; quyền theo phiên giáo viên; thêm lọc theo bài giao, ba thẻ "ai cần chú ý", sửa phán định từng ý, lưu phán định trước/sau, xác nhận đã kiểm và duyệt xong kèm mốc thời gian, xuất CSV.

## Impact

- Máy chủ: `server/crates/readclue-server/src/routes/classroom.rs` (bảng điểm, chi tiết, tổng quan) hoặc mô-đun mới `routes/gradebook.rs`; đường mới dưới `/api/teacher/classes/:id/…` (sửa ý, xác nhận đã kiểm, duyệt xong bài giao, xuất CSV, số liệu khớp AI).
- Dữ liệu: migration `0007` thêm bảng phán định từng ý và điểm câu của giáo viên, cột mốc kiểm/duyệt xong ở bài làm và bài giao.
- Web: `web/src/pages/Teacher.tsx` (thẻ tổng quan, bộ lọc, xuất CSV, duyệt xong), màn chi tiết bài làm (danh sách ý, tô `trich`, nút đạt/không), `api.ts`.
- Phụ thuộc: T23 (kết quả chấm từng ý `dat`/`trich`/`cach_cham`), T26 (điểm lần đầu/lần sửa; chưa có thì chỉ một lần làm), T27 (`current_teacher`, `owned_class`, xoá học sinh cascade).
- Change dùng kết quả: T30 đọc điểm lần đầu đã kiểm; T29 (`platform/pilot-metrics`) đọc mốc E1 và tỉ lệ ý sửa E2; T24 đối chiếu tỉ lệ ý sửa với độ khớp của bộ đo A5.
