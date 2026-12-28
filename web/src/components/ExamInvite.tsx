import { useState } from "react";
import { Link } from "react-router-dom";
import { examSource, formatPoints, loadStore, suggestExam } from "../exam";
import { useProgress } from "../store";
import { useAsync } from "./common";

/**
 * Dải mời làm đề đúng lớp ở đầu trang chủ. Nút phụ, vì việc chính mỗi ngày vẫn là "Nhiệm vụ hôm nay".
 * Chưa có đề nào hợp, đang tải hay lỗi thì không hiện gì: trang chủ không phụ thuộc vào đề.
 */
export function ExamInvite() {
  const { progress } = useProgress();
  const { data } = useAsync(() => examSource.list(), []);
  const [store] = useState(loadStore);
  const exam = suggestExam(data ?? [], progress.profile, store);
  if (!exam) return null;
  const ip = store.inProgress?.examId === exam.id ? store.inProgress : null;
  return (
    <section className="card exam-invite" aria-labelledby="moi-lam-de">
      <div className="exam-invite-body">
        <span className="muted small">{ip ? "Em đang làm dở" : "Đề dành cho em"}</span>
        <h2 id="moi-lam-de">{exam.ten}</h2>
        <span className="muted small">
          {exam.mau.so_cau} câu · {exam.mau.thoi_gian_phut} phút · {formatPoints(exam.mau.tong)} điểm
        </span>
      </div>
      <Link className="btn" to={`/de-thi/${exam.id}${ip?.assignmentId ? `?bai-giao=${ip.assignmentId}` : ""}`} aria-label={`${ip ? "Làm tiếp" : "Xem đề"} ${exam.ten}`}>
        {ip ? "Làm tiếp" : "Xem đề"}
      </Link>
    </section>
  );
}
