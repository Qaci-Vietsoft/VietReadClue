import type { Genre, Skill } from "./api";
import { PASS, type Goal } from "./progress";

export const GENRES: Genre[] = ["tho", "truyen", "nghi_luan", "thong_tin"];
export const SKILLS: Skill[] = ["nhan_biet", "thong_hieu", "van_dung"];

export const genreName: Record<Genre, string> = {
  tho: "Thơ",
  truyen: "Truyện",
  nghi_luan: "Nghị luận",
  thong_tin: "Thông tin",
};

export const skillName: Record<Skill, string> = {
  nhan_biet: "Nhận biết",
  thong_hieu: "Thông hiểu",
  van_dung: "Vận dụng",
};

export const GOAL_NAME: Record<Goal, string> = { on_thi_10: "Ôn thi vào 10", moi_ngay: "Luyện mỗi ngày" };

/**
 * Một thang điểm và một bộ màu cho mọi trang: xanh lá từ 80%, xanh chàm 60–79%, vàng cam dưới 60%.
 * Không dùng đỏ cho điểm: đỏ chỉ dành cho lựa chọn sai, lỗi, quá hạn và việc xoá.
 */
export type Tone = "good" | "mid" | "low";
export const scoreTone = (score: number): Tone => (score >= 0.8 ? "good" : score >= PASS ? "mid" : "low");

export const pct = (x: number) => `${Math.round(x * 100)}%`;
/** Phần trăm giữ một chữ số thập phân kiểu Việt Nam ("62,5%", "100%"), dùng khi so lần đầu và sau sửa. */
export const pctFine = (x: number) => `${(Math.round(x * 1000) / 10).toString().replace(".", ",")}%`;

/** "12/12" và "19:30 12/12/26" theo giờ trên máy. */
export const day = (iso: string) => new Date(iso).toLocaleDateString("vi-VN", { day: "numeric", month: "numeric" });
export const dayTime = (iso: string) => new Date(iso).toLocaleString("vi-VN", { dateStyle: "short", timeStyle: "short" });
