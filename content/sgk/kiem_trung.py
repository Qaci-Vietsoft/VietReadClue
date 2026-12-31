#!/usr/bin/env python3
"""Kiểm văn bản của đề mới có trùng tác phẩm trong sách giáo khoa không.

    python3 -I content/sgk/kiem_trung.py <tệp .txt hoặc .json>...

So tên bài (bỏ dấu, bỏ phần trong ngoặc) với danh-sach-loai-tru.json. Trùng tên thì báo TRÙNG và
trả mã lỗi. Tên gần giống (tên này nằm trong tên kia) thì báo XEM LẠI để người quyết định.
"""
import json
import re
import sys
import unicodedata
from pathlib import Path

DAY = Path(__file__).resolve().parent


def gon(s):
    s = re.sub(r"\([^)]*\)|\btrích\b", " ", s, flags=re.I).lower().replace("đ", "d")
    s = "".join(c for c in unicodedata.normalize("NFD", s) if not unicodedata.combining(c))
    return " ".join(re.findall(r"[a-z0-9]+", s))


def ten_bai(p):
    raw = Path(p).read_text(encoding="utf-8")
    if p.endswith(".json"):
        d = json.loads(raw)
        return [v["passage"]["title"] for v in d.get("van_ban", [])] or [d["title"]]
    return re.findall(r"^title: (.+)$", raw, re.M)[:1]


def main():
    bai = json.loads((DAY / "danh-sach-loai-tru.json").read_text(encoding="utf-8"))["bai"]
    sgk = {}
    for b in bai:
        sgk.setdefault(gon(b["ten"]), []).append(b)
    trung = xem = 0
    for p in sys.argv[1:]:
        for ten in ten_bai(p):
            k = gon(ten)
            if k in sgk:
                trung += 1
                print("TRÙNG   ", ten, "|", ", ".join(sorted({f"{b['bo']} lớp {b['lop']}" for b in sgk[k]})))
                continue
            gan = [b for s, bs in sgk.items() if len(s.split()) > 1 and (f" {s} " in f" {k} " or (len(k.split()) > 1 and f" {k} " in f" {s} ")) for b in bs]
            if gan:
                xem += 1
                print("XEM LẠI ", ten, "|", "; ".join(sorted({f"{b['ten']} ({b['bo']} lớp {b['lop']})" for b in gan})))
    print(f"{len(sys.argv) - 1} tệp: {trung} trùng, {xem} cần xem lại.")
    sys.exit(1 if trung else 0)


if __name__ == "__main__":
    main()
