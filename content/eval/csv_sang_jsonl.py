#!/usr/bin/env python3
"""Chuyển bảng nhãn của giáo viên (CSV) thành bộ đo grading.jsonl.

    cd server
    cargo run -q --bin eval-grading -- --liet-ke-cau > /tmp/cau.tsv
    python3 ../content/eval/csv_sang_jsonl.py ../content/eval/nhap/bai-lam-2026-12.csv /tmp/cau.tsv > ../content/eval/grading.jsonl
    cargo run --bin eval-grading -- --kiem

Dòng chưa gán đủ ý hoặc thiếu mã người gán bị bỏ qua và đếm ra màn hình lỗi: công cụ không tự điền nhãn.
Ô y1..y4 nhận 1/0, x (đạt), đạt/không, true/false.
"""
import csv
import json
import re
import sys

DAT = {"1", "x", "đạt", "dat", "true", "có", "co"}
KHONG = {"0", "không", "khong", "false", "không đạt", "khong dat", "chưa đạt"}


def nhan(o):
    o = o.strip().lower()
    return True if o in DAT else False if o in KHONG else None


def main(tep_csv, tep_cau):
    cau = {}
    with open(tep_cau, encoding="utf-8") as f:
        for d in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            cau[d["nguon_cau_hoi"], d["van_ban"], d["cau"]] = int(d["so_y"]), d["rubric_sha"]
    xong, bo, loi = 0, 0, []
    with open(tep_csv, encoding="utf-8-sig", newline="") as f:
        for so, d in enumerate(csv.DictReader(f), 2):
            khoa = d["nguon_cau_hoi"], d["van_ban"], d["cau"].strip()
            if khoa not in cau:
                loi.append(f"dòng {so}: không có câu {khoa[1]} số {khoa[2]}")
                continue
            so_y, sha = cau[khoa]
            y = [nhan(d.get(f"y{i + 1}") or "") for i in range(so_y)]
            if None in y or not d["nguoi_gan"].strip():
                bo += 1
                continue
            if not re.fullmatch(r"GV\d+", d["nguoi_gan"].strip()):
                loi.append(f"dòng {so}: người gán cần dạng GV1, GV2")
                continue
            ra = {"id": d["id"], "nguon_cau_hoi": khoa[0], "van_ban": khoa[1], "cau": int(khoa[2]), "rubric_sha": sha,
                  "bai_lam": d["bai_lam"], "nguon_bai": d["nguon_bai"], "nhom": d["nhom"].split(),
                  "gv": {"y": y, "nguoi_gan": d["nguoi_gan"].strip(), "ghi_chu": d["ghi_chu"]}}
            if nhan(d.get("dong_y") or ""):
                ra["dong_y"] = True
            print(json.dumps(ra, ensure_ascii=False))
            xong += 1
    print(f"{xong} bài có nhãn, {bo} bài chưa gán xong.", *loi, sep="\n", file=sys.stderr)
    return 1 if loi else 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
