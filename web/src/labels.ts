import type { Genre, Skill } from "./api";
import type { Goal } from "./progress";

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

export const pct = (x: number) => `${Math.round(x * 100)}%`;
