/**
 * Nội dung trang chính sách quyền riêng tư. BẢN NHÁP: người phụ trách pháp chế phải đọc, sửa và duyệt
 * trước khi đặt `READCLUE_POLICY_VERSION` trên máy chủ (docs/pilot-runbook.md). Sửa nội dung sau khi
 * duyệt thì đổi cả số phiên bản.
 */
export const POLICY: { id: string; title: string; paras: string[]; items?: string[] }[] = [
  {
    id: "ai-dung",
    title: "Khi nào cần đồng ý",
    paras: [
      "Em tự luyện không cần tài khoản. Tiến độ khi đó chỉ nằm trong trình duyệt của em và em tự xoá được ở trang Tiến độ.",
      "Khi em vào lớp bằng mã của thầy cô, bài làm được lưu trên máy chủ để thầy cô chấm. Việc này cần phụ huynh đồng ý trước. Chưa có phiếu thì bài vẫn được chấm nhưng không lưu.",
    ],
  },
  {
    id: "luu-gi",
    title: "ReadClue lưu những gì",
    paras: ["Với học sinh trong lớp, máy chủ lưu:"],
    items: [
      "Biệt danh em tự đặt và lớp em tham gia.",
      "Câu trả lời, câu căn cứ em tô, điểm, nhận xét và phần thầy cô sửa.",
      "Ngày thầy cô nhận phiếu đồng ý, phiếu giấy hay biểu mẫu, và gia đình chọn nhận báo cáo qua kênh nào.",
      "Ở lớp thử nghiệm: em có luyện bài trong ngày hay không, ghi dưới một mã số ngẫu nhiên, không kèm nội dung bài.",
    ],
  },
  {
    id: "khong-luu",
    title: "ReadClue không hỏi những gì",
    paras: ["ReadClue không hỏi họ tên đầy đủ, ngày sinh, địa chỉ, số điện thoại hay email của học sinh và phụ huynh. Thầy cô giữ phiếu đồng ý, ReadClue không nhận bản chụp phiếu."],
  },
  {
    id: "lam-gi",
    title: "Dữ liệu dùng để làm gì",
    paras: ["Để chấm bài, giúp thầy cô thấy em cần luyện gì, và soạn báo cáo tuần cho gia đình. Không quảng cáo, không bán, không dùng cho việc khác."],
  },
  {
    id: "ai-xem",
    title: "Ai xem được",
    paras: [
      "Thầy cô phụ trách lớp xem được bài của lớp mình. Người quản trị ReadClue xem được khi cần sửa lỗi. Học sinh khác không xem được bài của em.",
      "Dữ liệu đặt trên máy chủ của Microsoft Azure và cơ sở dữ liệu Neon tại Singapore.",
      "Khi bật AI chấm bài, câu trả lời của em được gửi tới nhà cung cấp mô hình AI ở nước ngoài sau khi đã che số điện thoại, email và thông tin tương tự. Điểm AI chấm luôn có ghi chú, thầy cô kiểm và sửa được.",
    ],
  },
  {
    id: "bao-lau",
    title: "Lưu trong bao lâu",
    paras: [],
    items: [
      "Em vào lớp mà quá 7 ngày chưa có phiếu và chưa có bài nào được lưu: biệt danh bị xoá.",
      "Khi thầy cô xoá em khỏi lớp hoặc phụ huynh rút đồng ý: bài làm, báo cáo và biệt danh bị xoá ngay, không khôi phục được.",
      "Khi lớp thử nghiệm kết thúc: thời hạn giữ dữ liệu đang chờ chốt trước khi chính sách có hiệu lực.",
    ],
  },
  {
    id: "quyen",
    title: "Quyền của gia đình",
    paras: [
      "Phụ huynh có thể hỏi thầy cô để xem bài của con, sửa thông tin sai, rút đồng ý hoặc yêu cầu xoá bất cứ lúc nào. Rút đồng ý không ảnh hưởng điểm ở trường và con vẫn tự luyện được trên ReadClue.",
      "Cách nhanh nhất là nhắn thầy cô phụ trách lớp, hoặc gửi yêu cầu bằng mẫu dưới đây. Thầy cô sẽ hỏi lại gia đình rồi mới xoá.",
    ],
  },
];
