import { useState } from "react";
import { Link } from "react-router-dom";
import { examSource, formatPoints, loadStore, suggestExam } from "../exam";
import { useProgress } from "../store";
import { useAsync } from "./common";
import { FileText, Icon } from "./icons";
import { Sec } from "./Sec";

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
    <Sec id="moi-lam-de" title={ip ? "Em đang làm dở" : "Đề dành cho em"} panel>
      <div className="exam-invite">
      <div className="exam-invite-top" data-genre="de">
      <span className="tile-icon"><Icon as={FileText} size={22} /></span>
      <div className="exam-invite-body">
        <span className="exam-invite-name">{exam.ten}</span>
        <span className="muted small">
          {exam.mau.so_cau} câu, {exam.mau.thoi_gian_phut} phút, {formatPoints(exam.mau.tong)} điểm
        </span>
      </div>
      </div>
      <Link className="btn" to={`/de-thi/${exam.id}${ip?.assignmentId ? `?bai-giao=${ip.assignmentId}` : ""}`} aria-label={`${ip ? "Làm tiếp" : "Xem đề"} ${exam.ten}`}>
        {ip ? "Làm tiếp" : "Xem đề"}
      </Link>
      </div>
    </Sec>
  );
}
