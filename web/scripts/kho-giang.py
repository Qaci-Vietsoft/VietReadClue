"""Kho tiếng và kịch bản buổi giảng, để riêng tư trên Hugging Face. Repo chỉ giữ mã bản đang dùng (`web/giang.rev`).

    uvx --from huggingface_hub python web/scripts/kho-giang.py tai     # tải về web/public/giang, trước khi dựng web
    uvx --from huggingface_hub python web/scripts/kho-giang.py day     # đẩy bản trên máy lên, ghi lại web/giang.rev
    uvx --from huggingface_hub python web/scripts/kho-giang.py soat    # chỉ kiểm đủ tệp, không cần mạng

Cần `HUGGINGFACE_API_KEY` và `HUGGINGFACE_GIANG_REPO` trong môi trường hoặc trong `.env` ở gốc dự án. `tai` không đè lên kịch
bản hay tiếng đã sửa trên máy mà chưa đẩy: nó dừng và kể tên, muốn bỏ bản trên máy thì thêm `--de`.
"""
import hashlib, json, os, re, shutil, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GIANG, REV = ROOT / "web/public/giang", ROOT / "web/giang.rev"
EXPLAIN = ROOT / "corpus/private/giai-thich"
#: Tệp nằm ở kho; `nhip.json` và lời chào chung `dong-hanh/bai.json` vẫn theo repo.
MINE = ["giang/*/*/*.m4a", "giang/*/bai.json"]


def setting(name):
    if os.environ.get(name):
        return os.environ[name]
    env = ROOT / ".env"
    found = re.search(rf"^(?:export )?{name}=(.+)$", env.read_text(), re.M) if env.is_file() else None
    if not found:
        sys.exit(f"Thiếu {name}: đặt trong môi trường hoặc trong .env ở gốc dự án.")
    return found[1].strip().strip("\"'")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def same(p, f):
    """Tệp trên máy có đúng là tệp `f` ở kho không. Tệp nhỏ thì kho chỉ cho mã kiểu git."""
    if f.lfs:
        return f.lfs.sha256 == sha(p)
    data = p.read_bytes()
    return f.blob_id == hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def local():
    return {f"giang/{p.relative_to(GIANG)}": p for pat in ("*/*/*.m4a", "*/bai.json") for p in GIANG.glob(pat)}


def missing():
    """Câu có trong `nhip.json` mà không có tiếng, và buổi giảng không có kịch bản."""
    out = []
    for f in GIANG.glob("*/*/nhip.json"):
        out += [str(p.relative_to(GIANG)) for k in json.loads(f.read_text()) if not (p := f.parent / f"{k}.m4a").is_file()]
    return out + [f"{d.name}/bai.json" for d in GIANG.iterdir() if d.is_dir() and not (d / "bai.json").is_file()]


def check():
    if lost := missing():
        sys.exit(f"Thiếu {len(lost)} tệp buổi giảng, ví dụ: {', '.join(sorted(lost)[:5])}. Chạy `kho-giang.py tai`.")
    print(f"Đủ tiếng và kịch bản cho {sum(d.is_dir() for d in GIANG.iterdir())} thư mục.")


def pull(force):
    from huggingface_hub import snapshot_download

    with tempfile.TemporaryDirectory() as tmp:
        got = Path(snapshot_download(setting("HUGGINGFACE_GIANG_REPO"), repo_type="dataset", revision=REV.read_text().strip(), token=setting("HUGGINGFACE_API_KEY"), allow_patterns=MINE, local_dir=tmp))
        new = {str(p.relative_to(got)): p for pat in MINE for p in got.glob(pat)}
        here = local()
        changed = [k for k, p in new.items() if k in here and sha(here[k]) != sha(p)]
        if changed and not force:
            sys.exit(f"{len(changed)} tệp trên máy khác bản ở kho, ví dụ: {', '.join(sorted(changed)[:5])}. Đẩy lên bằng `day`, hoặc thêm --de để lấy bản ở kho.")
        for k, p in new.items():
            if k not in here or k in changed:
                to = GIANG.parent / k
                to.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(p, to)
        print(f"Kho có {len(new)} tệp, thay hoặc thêm {len([k for k in new if k not in here or k in changed])}.")
    check()


def push():
    from huggingface_hub import CommitOperationAdd, HfApi

    check()
    api, repo = HfApi(token=setting("HUGGINGFACE_API_KEY")), setting("HUGGINGFACE_GIANG_REPO")
    api.create_repo(repo, repo_type="dataset", private=True, exist_ok=True)
    if not api.repo_info(repo, repo_type="dataset").private:
        sys.exit("Kho đang công khai. Chuyển sang riêng tư rồi chạy lại: kịch bản không được để lộ.")
    files = local() | {f"giai-thich/{p.name}": p for p in EXPLAIN.glob("*.json")}
    done = api.create_commit(repo, [CommitOperationAdd(k, p) for k, p in sorted(files.items())], commit_message=f"{len(files)} tệp", repo_type="dataset")
    there = {f.rfilename: f for f in api.repo_info(repo, repo_type="dataset", revision=done.oid, files_metadata=True).siblings}
    wrong = [k for k, p in files.items() if k not in there or not same(p, there[k])]
    if wrong:
        sys.exit(f"Đẩy lên rồi mà {len(wrong)} tệp không khớp, ví dụ: {wrong[:5]}. Chưa ghi web/giang.rev.")
    REV.write_text(done.oid + "\n")
    print(f"Đã đẩy và đối chiếu {len(files)} tệp. Bản {done.oid[:10]} ghi ở web/giang.rev.")


what = sys.argv[1] if len(sys.argv) > 1 else ""
if what == "tai":
    pull("--de" in sys.argv)
elif what == "day":
    push()
elif what == "soat":
    check()
else:
    sys.exit(__doc__)
