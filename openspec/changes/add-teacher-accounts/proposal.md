# Proposal

## Why

Giáo viên hiện mở lớp bằng một khoá dài phải chép tay, mỗi khoá chỉ mở một lớp, mất khoá là mất lớp; học sinh phải gõ mã 6 ký tự. Đợt D (UC-05, UC-06) và mọi change phía giáo viên ở đợt 2 (T32 nhập văn bản riêng, T33 duyệt điểm từng ý) cần một định danh giáo viên ổn định, nên T27 phải xong trước ở đợt 1 (roadmap D1, D4).

## What Changes

- Giáo viên (người lớn) đăng nhập bằng tài khoản Google; máy chủ kiểm chữ ký định danh bằng khoá công khai của Google rồi cấp phiên riêng của ReadClue. Học sinh vẫn không có tài khoản.
- Một giáo viên có nhiều lớp; danh sách lớp chỉ gồm lớp của chính giáo viên đó.
- **BREAKING**: tạo lớp cần đăng nhập; lớp mới không còn khoá giáo viên. Khoá giáo viên cũ không còn mở bảng điều khiển, chỉ dùng một lần để nhận lớp cũ về tài khoản.
- Học sinh vào lớp bằng link hoặc mã QR do giáo viên chia sẻ (mã lớp điền sẵn); gõ mã vẫn dùng được. Giáo viên đổi được mã lớp để vô hiệu link cũ.
- Giáo viên xoá học sinh khỏi lớp; máy chủ xoá luôn mọi bài làm của em đó.
- Phân quyền giáo viên chuyển từ khoá theo lớp sang phiên tài khoản: mỗi yêu cầu theo lớp kiểm lớp thuộc giáo viên đang đăng nhập.
- Bất biến "chỉ gateway mô hình có đường ra mạng" có đúng một ngoại lệ: tải khoá công khai Google ở một tệp, một địa chỉ cố định, chỉ GET; bài kiểm bất biến canh ngoại lệ này.

## Capabilities

### New Capabilities

- `platform/teacher-accounts`: đăng nhập Google cho giáo viên, phiên máy chủ, danh sách nhiều lớp, nhận lớp cũ bằng khoá, dữ liệu giáo viên tối thiểu và ngoại lệ đường ra mạng để tải khoá công khai Google.

### Modified Capabilities

- `classroom/classes`: tạo lớp gắn tài khoản thay cho khoá (bỏ requirement tạo lớp bằng khoá); vào lớp bằng link/QR; giáo viên đổi mã lớp; giáo viên xoá học sinh và bài làm.
- `platform/model-gateway`: requirement "Mọi văn bản gửi mô hình qua lớp che định danh" thêm ngoại lệ đúng một đường ra mạng là tải khoá công khai Google (không đổi các requirement T23 sở hữu).
- `platform/access-control`: ba loại quyền thành thẻ học sinh, phiên giáo viên, khoá duyệt; khoá giáo viên cũ chỉ để nhận lớp; mọi yêu cầu theo lớp cần phiên của giáo viên sở hữu lớp.

## Impact

- Máy chủ: mô-đun mới xác thực giáo viên và tải khoá Google trong `server/crates/readclue-server/src/`, `routes/classroom.rs` (đường theo lớp, xoá học sinh, đổi mã, nhận lớp), `routes/mod.rs` (thay `teacher_class_id` bằng kiểm phiên + quyền sở hữu lớp), `lib.rs` (cấu hình đăng nhập), `Cargo.toml` thêm thư viện JWT và khách HTTP cho crate máy chủ.
- Dữ liệu: migration `0003` thêm bảng giáo viên, phiên giáo viên, cột chủ lớp; khoá giáo viên thành tuỳ chọn.
- Bất biến: `server/crates/llm-gateway/tests/no_bypass.rs` thêm ngoại lệ có canh. Spec `platform/model-gateway` (chủ T23) đang ghi "không thành phần nào khác được mở kết nối mạng"; cần T23 ghi nhận ngoại lệ này.
- Web: `web/src/pages/Teacher.tsx` (đăng nhập, danh sách lớp, nhận lớp, link/QR, xoá HS), `ClassPage.tsx` (vào lớp từ link), `api.ts`, `store.tsx`, tệp mới nạp đăng nhập Google; sinh QR ngay trên trình duyệt.
- Triển khai (T28): cần dự án Firebase và biến cấu hình đăng nhập cho máy chủ và web.
- Change phụ thuộc: T32 (`add-teacher-import`) và T33 (`add-class-grading-review`) dùng định danh giáo viên và phân quyền theo lớp của change này.
