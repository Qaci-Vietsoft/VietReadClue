import { useNavigate } from "react-router-dom";
import { Icon, Search } from "./icons";

/** Ô tìm bài ở trang Hôm nay: Enter thì sang Thư viện với chữ đã gõ. */
export function SearchBox() {
  const navigate = useNavigate();
  return (
    <form
      className="search-box"
      role="search"
      onSubmit={(e) => {
        e.preventDefault();
        const q = String(new FormData(e.currentTarget).get("tim") ?? "").trim();
        navigate(q ? `/thu-vien?tim=${encodeURIComponent(q)}` : "/thu-vien");
      }}
    >
      <Icon as={Search} size={18} />
      <input type="search" name="tim" aria-label="Tìm bài đọc theo tên bài hoặc tác giả" placeholder="Tìm bài đọc…" autoComplete="off" enterKeyHint="search" />
    </form>
  );
}
