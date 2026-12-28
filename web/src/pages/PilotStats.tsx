import { useState } from "react";
import { api, type Metric, type PilotClassStats, type PilotStats as Stats } from "../api";
import { ErrorBox } from "../components/common";
import { formatPoints } from "../exam";
import { pct } from "../labels";

/** "8/20 (40%) · ngưỡng 40% · thiếu dữ liệu 0": luôn có tử và mẫu vì lớp thử nghiệm ít em. */
export function metricText(m: Metric): string {
  const parts = [m.mau > 0 ? `${m.tu}/${m.mau} (${pct(m.ty_le ?? m.tu / m.mau)})` : `${m.tu}/0, chưa có dữ liệu`];
  if (m.nguong != null) parts.push(`ngưỡng ${pct(m.nguong)}`);
  if (m.thieu !== undefined) parts.push(`thiếu dữ liệu ${m.thieu}`);
  return parts.join(" · ");
}

/** Số liệu lớp thử nghiệm cho người vận hành (T29). Khoá chỉ giữ trong trang, không lưu trên máy. */
export function PilotStats() {
  const [key, setKey] = useState("");
  const [data, setData] = useState<Stats | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  return (
    <div className="stack">
      <h1 style={{ margin: 0 }}>Số liệu lớp thử nghiệm</h1>
      <form
        className="consent-form stats-key"
        onSubmit={async (e) => {
          e.preventDefault();
          setBusy(true);
          setErr(null);
          try {
            setData(await api.pilotStats(key.trim()));
          } catch (x) {
            setErr((x as Error).message);
          } finally {
            setBusy(false);
          }
        }}
      >
        <div className="field"><label htmlFor="pk">Khoá vận hành</label><input id="pk" type="password" value={key} onChange={(e) => setKey(e.target.value)} autoComplete="off" required /></div>
        <button className="btn primary" disabled={busy || !key.trim()}>{busy ? "Đang tính…" : data ? "Tính lại" : "Xem số liệu"}</button>
      </form>
      {err && <ErrorBox message={err} />}
      {data && data.lop.length === 0 && <p className="muted">Chưa có lớp thử nghiệm nào.</p>}
      {data?.tiet_kiem_trung_vi != null && <p style={{ margin: 0 }}>Trung vị thời gian thầy cô tiết kiệm được: <b>{pct(data.tiet_kiem_trung_vi)}</b> trên {data.lop.length} lớp.</p>}
      {data?.lop.map((c) => <ClassStats key={c.lop} c={c} />)}
      {data && data.lop.length > 0 && <p className="small muted">Lớp thử nghiệm ít em nên các tỉ lệ này chỉ để chọn hướng thử tiếp, không phải kết luận thống kê.</p>}
    </div>
  );
}

function ClassStats({ c }: { c: PilotClassStats }) {
  const time = c.e1;
  const rows: [string, string][] = [
    ["Đã có phiếu đồng ý", metricText(c.xac_nhan)],
    ["Quay lại ngày 7", metricText(c.ngay7.chung)],
    ["Nhóm thầy cô giao bài", metricText(c.ngay7.gv_giao)],
    ["Nhóm tự chọn bài", metricText(c.ngay7.tu_chon)],
    ["Bắt đầu muộn, không tính ở trên", `${c.ngay7.bat_dau_muon} em`],
    ["Thời gian của thầy cô", time.can_do_lai ? "chưa có mốc cũ, cần đo lại" : `${time.phut_cu} → ${time.phut_moi} phút, tiết kiệm ${pct(time.tiet_kiem ?? 0)} · ngưỡng ${pct(time.nguong)} · ${time.chua_duyet_xong} bài chưa duyệt xong`],
    ["Ý AI chấm phải sửa", metricText(c.e2.sua)],
    ["Ý AI chấm đã được kiểm", metricText(c.e2.do_phu)],
    ["Ý chấm từ khoá phải sửa", metricText(c.e2.tu_khoa)],
    ["Câu AI soạn duyệt nguyên", metricText(c.duyet_ai.nguyen)],
    ["Câu AI soạn sửa rồi duyệt", metricText(c.duyet_ai.sua_roi_duyet)],
    ["Câu AI soạn bị loại", metricText(c.duyet_ai.loai)],
    ["Điểm đề trước và sau", c.truoc_sau.truoc !== null && c.truoc_sau.sau !== null ? `${pct(c.truoc_sau.truoc)} → ${pct(c.truoc_sau.sau)} trên ${c.truoc_sau.du_hai_de} em · ${c.truoc_sau.bo_do} em chưa làm đề sau` : `chưa có em nào làm đủ hai đề · ${c.truoc_sau.bo_do} em chưa làm đề sau`],
    ["Phụ huynh chấp nhận giá", `${metricText(c.gia.chap_nhan)} · ${c.gia.gui_loi} gửi lỗi · ${c.gia.phan_hoi_muon} trả lời muộn`],
    ["Đặt trước", `${c.gia.dat_truoc} hộ · ${formatPoints(c.gia.luot_xem)} lượt xem`],
  ];
  return (
    <section className="card" aria-labelledby={`lop-${c.lop}`}>
      <h2 id={`lop-${c.lop}`}>Lớp {c.lop}, từ ngày {new Date(c.day1).toLocaleDateString("vi-VN")}{c.ket_thuc && " (đã kết thúc)"}</h2>
      <dl className="stat-rows">
        {rows.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}
      </dl>
    </section>
  );
}
