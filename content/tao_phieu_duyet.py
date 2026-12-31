#!/usr/bin/env python3
"""Sinh content/PHIEU-DUYET.md: một phiếu cho giáo viên gồm mọi văn bản và câu hỏi đang chờ duyệt.

Chạy lại sau khi sửa content/seed, content/drafts hoặc content/exams:
    python3 content/tao_phieu_duyet.py
"""
import json
from pathlib import Path

C = Path(__file__).parent
LOAI = {"truyen": "Truyện", "tho": "Thơ", "nghi_luan": "Nghị luận", "thong_tin": "Thông tin"}
MUC = {"nhan_biet": "Nhận biết", "thong_hieu": "Thông hiểu", "van_dung": "Vận dụng"}


def doc(thu_muc):
    ps = [json.loads(f.read_text(encoding="utf-8")) for f in sorted((C / thu_muc).glob("*.json"))]
    return sorted(ps, key=lambda p: (p["grade"], list(LOAI).index(p["genre"]), p["title"]))


def cho_duyet(p):
    return [q for q in p["questions"] if q.get("origin") == "ai" and not q.get("review")]


def viet_cau(ra, cau):
    for n, q in cau:
        ra += [f"**{n}. {MUC[q['skill']]}.** {q['prompt']}", ""]
        ra += [f"- Ý chấm: {r['y']}" + (f" (cần {r['so_can']})" if r.get("so_can") else "") for r in q["rubric"]]
        ra += ["", "☐ Duyệt  ☐ Sửa  ☐ Loại  Ghi chú: ……………………………………", ""]


mau, nhap = doc("seed"), doc("drafts")
de = [json.loads(f.read_text(encoding="utf-8")) for f in sorted((C / "exams").glob("*.json"))]
cau_mau, cau_nhap = sum(len(cho_duyet(p)) for p in mau), sum(len(cho_duyet(p)) for p in nhap)
cau_de = sum(1 for d in de for q in d["cau"] if not q.get("review"))

ra = [
    "# Phiếu duyệt bài đọc và câu hỏi", "",
    "Tệp này do `content/tao_phieu_duyet.py` sinh ra, đừng sửa tay.", "",
    "Dành cho giáo viên Ngữ văn. Mọi câu dưới đây do AI soạn và **học sinh chưa thấy**. Câu chỉ mở khi được duyệt trên trang `/duyet`; phiếu này để đọc và ghi chú trước.", "",
    "| Phần | Văn bản | Câu chờ duyệt | Vì sao nên làm theo thứ tự này |", "|---|---|---|---|",
    f"| 1. Bài đang mở | {len(mau)} | {cau_mau} | Mỗi bài mới mở được 1 hoặc 2 câu. Duyệt xong thì học sinh có đủ 5 câu. |",
    f"| 2. Bài mới | {len(nhap)} | {cau_nhap} | Duyệt cả văn bản lẫn câu hỏi thì thư viện có thêm bài. |",
    f"| 3. Đề thi thử | {len(de)} | {cau_de} | Phiếu riêng: [exams/PHIEU-DUYET.md](exams/PHIEU-DUYET.md). |", "",
    "## Xem gì ở mỗi câu", "",
    "1. Câu hỏi có rõ và hợp với lớp không?",
    "2. Các ý chấm có thiếu cách trả lời đúng nào không? Máy chấm theo từ khoá, nên học sinh diễn đạt khác có thể bị chấm thiếu. Xem và thêm từ khoá trên `/duyet`.",
    "3. Học sinh chép lại văn bản có được điểm oan không?",
    "4. Câu vận dụng không có một đáp án đúng. Máy chỉ kiểm bài viết có đủ các phần được yêu cầu.", "",
    "Người duyệt (tên hoặc bí danh): ………………  Ngày: …………", "",
    "# Phần 1. Bài đang mở", "",
]
for p in mau:
    cau = [(n + 1, q) for n, q in enumerate(p["questions"]) if q in cho_duyet(p)]
    if cau:
        ra += [f"## {p['title']}", "", f"Lớp {p['grade']} · {LOAI[p['genre']]} · `seed/{p['slug']}.json`", ""]
        viet_cau(ra, cau)
ra += ["# Phần 2. Bài mới", ""]
for p in nhap:
    ra += [f"## {p['title']}", "", f"Lớp {p['grade']} · {LOAI[p['genre']]} · {p['author']} · `drafts/{p['slug']}.json`", "", f"Nguồn: {p['license_note']}", ""]
    ra += [f"> {d}  " if d.strip() else ">" for d in p["body"].split("\n")]
    ra += ["", "Văn bản: ☐ Dùng được  ☐ Cần sửa  ☐ Bỏ  Ghi chú: ……………………………………", ""]
    viet_cau(ra, list(enumerate(p["questions"], 1)))
(C / "PHIEU-DUYET.md").write_text("\n".join(ra).rstrip() + "\n", encoding="utf-8")
print(f"{len(mau)} bài đang mở ({cau_mau} câu), {len(nhap)} bài mới ({cau_nhap} câu), {len(de)} đề ({cau_de} câu)")
