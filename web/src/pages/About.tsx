import { Link } from "react-router-dom";
import { ArrowRight, Icon } from "../components/icons";
import { lowKeyExams } from "../progress";
import { useProgress } from "../store";

/** Trang giới thiệu, mở từ thanh bên (điện thoại: cuối trang). */
export function About() {
  const { progress } = useProgress();
  return (
    <div className="page about">
      <h1>ReadClue giúp em luyện đọc thế nào?</h1>
      <p className="about-lead">
        Em đọc văn bản ngoài sách giáo khoa, tự viết câu trả lời và chỉ ra câu làm căn cứ. ReadClue gợi ý để em tự sửa,
        không làm hộ.
      </p>
      <dl className="about-list">
        {!lowKeyExams(progress) && (
          <Feature title="Đúng cấu trúc đề">Câu hỏi tự luận theo ba mức nhận biết, thông hiểu, vận dụng như đề Hà Nội, TP.HCM.</Feature>
        )}
        <Feature title="Tô câu căn cứ">
          Em chỉ ra câu trong văn bản làm bằng chứng. Sai thì ReadClue tô vàng đúng chỗ cần đọc lại.
        </Feature>
        <Feature title="Lộ trình theo kỹ năng">Theo dõi từng kỹ năng ở từng thể loại, gợi ý bài vào chỗ em còn yếu.</Feature>
        <Feature title="An toàn cho học sinh">
          Luyện tự do không cần tài khoản, tiến độ lưu ngay trên máy này. Vào lớp chỉ cần biệt danh và phụ huynh đồng ý.
        </Feature>
      </dl>
      <p><Link className="btn primary" to="/thu-vien">Chọn một bài để đọc<Icon as={ArrowRight} /></Link></p>
    </div>
  );
}

const Feature = ({ title, children }: { title: string; children: React.ReactNode }) => <div><dt>{title}</dt><dd>{children}</dd></div>;
