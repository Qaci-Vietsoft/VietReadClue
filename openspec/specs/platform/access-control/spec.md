# platform/access-control Specification

## Purpose

Phân quyền giữa học sinh, giáo viên và người duyệt kho câu hỏi, và giữ đáp án kín với học sinh.

**Mức:** P0 (T06, T10, T14)

## Requirements

### Requirement: Đáp án không bao giờ gửi cho học sinh trước khi nộp
Mọi dữ liệu phát cho học sinh trước khi nộp (văn bản, bài luyện, đề xếp mức, bài giao) SHALL NOT chứa đáp án trắc nghiệm, rubric, từ khoá hay câu căn cứ.

#### Scenario: Đọc dữ liệu bài luyện
- **WHEN** công cụ bất kỳ đọc dữ liệu bài luyện trả cho học sinh
- **THEN** dữ liệu không có trường đáp án, rubric, từ khoá hay căn cứ

### Requirement: Ba loại quyền tách biệt
Hệ thống SHALL có ba loại thẻ truy cập: thẻ học sinh (cấp khi vào lớp), khoá giáo viên (cấp khi tạo lớp, chỉ mở lớp đó), và khoá duyệt (do người vận hành đặt, ít nhất 12 ký tự). Kho câu hỏi dùng chung MUST chỉ sửa được bằng khoá duyệt; khoá giáo viên không có quyền này vì ai cũng tự tạo được lớp. Khi chưa đặt khoá duyệt, chức năng duyệt bị tắt. Máy chủ chỉ lưu băm của thẻ học sinh và khoá giáo viên.

#### Scenario: Dùng khoá giáo viên để sửa kho
- **WHEN** một khoá giáo viên được gửi làm khoá duyệt
- **THEN** yêu cầu bị từ chối

#### Scenario: Chưa đặt khoá duyệt
- **WHEN** máy chủ chạy không có khoá duyệt
- **THEN** mọi yêu cầu duyệt trả lỗi bị cấm kèm lời báo chức năng chưa bật

### Requirement: Dữ liệu học sinh chỉ lên máy chủ khi vào lớp
Máy chủ SHALL chỉ lưu bài làm của học sinh đã vào lớp (có xác nhận phụ huynh đồng ý) và chỉ lưu biệt danh, không lưu định danh khác. Học sinh tự luyện không để lại dữ liệu trên máy chủ.

#### Scenario: Học sinh tự luyện
- **WHEN** học sinh không thuộc lớp nào nộp bài
- **THEN** không có bản ghi bài làm nào được tạo trên máy chủ
