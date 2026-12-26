import { useState } from "react";
import { CircleCheck, Icon, Lightbulb } from "./icons";

const POEM = ["Thân em vừa trắng lại vừa tròn,", "Bảy nổi ba chìm với nước non.", "Rắn nát mặc dầu tay kẻ nặn,", "Mà em vẫn giữ tấm lòng son."];
const ANSWER = 3;

/**
 * Giới thiệu cho người mở ReadClue lần đầu: nói app làm gì, rồi cho làm thử đúng việc đó trên một bài
 * thơ có trong kho (Bánh trôi nước, hết thời hạn bảo hộ). Không tính điểm, không lưu, không gửi đi.
 */
export function Welcome() {
  const [picked, setPicked] = useState<number | null>(null);
  const right = picked === ANSWER;
  return (
    <section className="welcome" aria-labelledby="gioi-thieu">
      <h1 id="gioi-thieu">Đọc kỹ, trả lời, rồi <span className="marker">chỉ ra câu chứng minh</span></h1>
      <p className="welcome-lead">ReadClue giúp học sinh lớp 6–9 luyện đọc hiểu. Câu nào chưa đúng, em được gợi ý để tự sửa.</p>
      <div className="card paper try">
        <p className="try-q" id="thu-cau-hoi"><b>Thử một câu:</b> câu thơ nào cho thấy người phụ nữ vẫn giữ phẩm chất của mình?</p>
        <div className="text poem try-lines" role="group" aria-labelledby="thu-cau-hoi">
          {POEM.map((line, i) => (
            <button key={i} type="button" aria-pressed={picked === i} className={`try-line${picked === i ? (right ? " expected" : " picked") : ""}`} onClick={() => setPicked(i)}>
              <span>{line}</span>
            </button>
          ))}
        </div>
        <p className="small muted poem-by">Bánh trôi nước, Hồ Xuân Hương</p>
        <p className="try-out" role="status">
          {picked === null ? "Bấm vào câu thơ em chọn." : right ? (
            <><Icon as={CircleCheck} size={18} /><span><b>Đúng rồi.</b> “Tấm lòng son” là điều không đổi, dù “rắn nát” do tay người khác.</span></>
          ) : (
            <><Icon as={Lightbulb} size={18} /><span><b>Chưa phải câu này.</b> Em tìm câu nói về một điều được giữ nguyên.</span></>
          )}
        </p>
      </div>
    </section>
  );
}
