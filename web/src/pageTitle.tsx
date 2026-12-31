import { useEffect, useRef } from "react";
import { useLocation, useNavigationType } from "react-router-dom";

const SITE = "ReadClue";
const TITLES: Record<string, string> = {
  "/": "Hôm nay",
  "/thu-vien": "Luyện đọc",
  "/xep-muc": "Bài xếp mức",
  "/lam-quen": "Làm quen",
  "/de-thi": "Kho đề",
  "/luyen-dang": "Luyện theo dạng",
  "/on-tap": "Ôn tập",
  "/tien-do": "Tiến độ",
  "/lop": "Lớp của em",
  "/gioi-thieu": "Về ReadClue",
  "/giao-vien": "Giáo viên",
  "/duyet": "Duyệt câu hỏi",
  "/giao-vien/nhap": "Nhập văn bản",
  "/chinh-sach": "Chính sách quyền riêng tư",
  "/thong-ke-thu-nghiem": "Số liệu lớp thử nghiệm",
};

const PREFIXES: [string, string][] = [
  ["/luyen/", "Bài đọc"],
  ["/hoc-voi-co/", "Học cùng thầy cô"],
  ["/de-thi/", "Đề thi"],
  ["/vao-lop/", "Vào lớp"],
  ["/giao-vien/van-ban/", "Văn bản của tôi"],
  ["/giao-vien/bao-cao/", "Báo cáo phụ huynh"],
  ["/dat-truoc/", "Hỏi ý kiến phụ huynh"],
];

const title = (name: string) => `${name} – ${SITE}`;

/** Tên trang riêng cho trang có nội dung tải về (tên bài đọc, tên đề). */
export function usePageTitle(name: string | null | undefined) {
  useEffect(() => {
    if (name) document.title = title(name);
  }, [name]);
}

/**
 * Mỗi lần đổi trang: đặt tên trang trên trình duyệt và đưa tiêu điểm về vùng nội dung, để bàn phím và
 * trình đọc màn hình bắt đầu từ đầu trang mới. Đặt trước `Routes`: trang nào tự đặt tên hay tự
 * đưa tiêu điểm (làm quen) thì chạy sau và được ưu tiên.
 */
export function RouteEffects() {
  const { pathname, search } = useLocation();
  const how = useNavigationType();
  const lop = new URLSearchParams(search).get("lop");
  const last = useRef<string | null>(null);

  useEffect(() => {
    const known = TITLES[pathname] ?? PREFIXES.find(([start]) => pathname.startsWith(start))?.[1] ?? "Không tìm thấy trang";
    document.title = title(known);
  }, [pathname]);

  useEffect(() => {
    const here = `${pathname}|${lop ?? ""}`;
    const first = last.current === null;
    if (last.current === here) return;
    last.current = here;
    if (first) return;
    if (how !== "POP") window.scrollTo?.({ top: 0 });
    document.getElementById("noi-dung")?.focus({ preventScroll: true });
  }, [pathname, lop, how]);
  return null;
}
