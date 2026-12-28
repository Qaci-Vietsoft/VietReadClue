//! Test lệnh `draft-content` (không cần cơ sở dữ liệu): soạn bằng mô hình giả qua gateway thật
//! (có lớp che định danh), kiểm cấu trúc 5 câu, thử lại, và không ghi tệp khi lỗi.
//! TC-032-1, TC-032-3 và các ca của task 3.3.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use llm_gateway::{DeterministicFakeProvider, Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::content::{check, SeedPassage};
use readclue_server::drafting::{draft_exam_file, draft_file, input_limit, SLOTS};
use readclue_server::exam::{ExamFile, ExamTemplate};
use readclue_server::exam_bank::Taxonomy;
use readclue_server::exam_style;
use serde_json::{json, Value};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rung-ngap-man.txt")
}

fn temp_dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("readclue-draft-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn fake_gateway() -> Gateway {
    Gateway::new(Arc::new(DeterministicFakeProvider), Duration::from_secs(5))
}

/// Mô hình giả theo kịch bản: mỗi lần gọi trả câu kế tiếp trong danh sách, ghi lại văn bản đã
/// che nó nhận được.
struct Scripted {
    replies: Vec<String>,
    calls: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl ModelProvider for Scripted {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        self.seen.lock().unwrap().push(prompt.masked_text().to_string());
        Ok(ModelReply::new(self.replies[n.min(self.replies.len() - 1)].clone()))
    }
}

fn scripted(replies: Vec<String>) -> (Gateway, Arc<AtomicUsize>, Arc<Mutex<Vec<String>>>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let p = Scripted { replies, calls: calls.clone(), seen: seen.clone() };
    (Gateway::new(Arc::new(p), Duration::from_secs(5)), calls, seen)
}

/// 5 câu đúng cấu trúc cho văn bản rừng ngập mặn (14 câu).
fn five() -> Vec<Value> {
    let mcq = |skill: &str, prompt: &str, choices: [&str; 4], answer: usize, ev: usize| {
        let mut ex: Vec<Value> = vec![json!("Văn bản không nói như vậy."); 4];
        ex[answer] = Value::Null;
        json!({"kind": "mcq", "skill": skill, "prompt": prompt, "choices": choices, "answer_index": answer,
               "choice_explanations": ex, "evidence": [ev], "explanation": "Câu căn cứ nêu rõ điều này."})
    };
    vec![
        mcq("nhan_biet", "Rừng ngập mặn mọc ở đâu?", ["Vùng đất bùn ven biển", "Trên núi cao", "Giữa sa mạc", "Ven hồ trên núi"], 0, 0),
        mcq("nhan_biet", "Rễ mắm giúp cây làm gì?", ["Giữ cây khỏi đổ", "Hô hấp khi đất ngập nước", "Hút nước ngọt", "Làm tổ cho chim"], 1, 4),
        mcq("thong_hieu", "Vì sao rừng được ví như lá chắn xanh?", ["Vì lá rất to", "Vì xanh quanh năm", "Vì giảm sức sóng và gió bão", "Vì ngăn người ra biển"], 2, 6),
        json!({"kind": "short", "skill": "thong_hieu", "prompt": "Nêu hai lợi ích của rừng ngập mặn.", "evidence": [6, 9], "rubric": [
            {"y": "Chắn sóng, bão", "tu_khoa": ["chắn sóng", "bão"], "goi_y": "Đoạn ba nói rừng che chắn đất liền trước điều gì?", "trong_so": 1},
            {"y": "Nguồn sống thủy sản", "tu_khoa": ["tôm", "cua", "sinh kế"], "goi_y": "Các gia đình ven biển sống nhờ gì?", "trong_so": 1}
        ]}),
        json!({"kind": "short", "skill": "van_dung", "prompt": "Em sẽ làm gì để bảo vệ rừng ngập mặn? Viết đoạn văn 5–7 dòng.", "evidence": [12], "rubric": [
            {"y": "Đề xuất cụ thể", "tu_khoa": ["trồng", "không chặt"], "goi_y": "Văn bản nêu nguyên nhân nào làm rừng bị thu hẹp?", "trong_so": 2},
            {"y": "Lí do gắn với văn bản", "tu_khoa": ["vì", "bởi"], "goi_y": "Việc đó quan trọng ra sao, dựa vào lợi ích của rừng?", "trong_so": 1}
        ]}),
    ]
}

#[tokio::test]
async fn tc_032_1_dung_cau_truc_5_cau_va_qua_buoc_kiem() {
    let out = temp_dir();
    let gateway = fake_gateway();
    let (path, drafted) = draft_file(Some(&gateway), &fixture(), &out, false).await.unwrap();
    assert_eq!(path, out.join("rung-ngap-man.json"));
    assert_eq!(drafted.attempts, 1);

    let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let shape: Vec<(&str, &str)> = p.questions.iter().map(|q| (q.skill.as_str(), q.kind.as_str())).collect();
    assert_eq!(shape, SLOTS.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(), "đúng 5 câu, đúng thứ tự");
    for q in &p.questions {
        assert_eq!(q.origin(), "ai");
        assert!(q.id.is_some() && q.review.is_none(), "có mã, chưa duyệt");
        assert!(!q.evidence.is_empty());
        match q.kind.as_str() {
            "mcq" => {
                let choices = q.choices.as_ref().unwrap();
                let ex = q.choice_explanations.as_ref().unwrap();
                let answer = q.answer_index.unwrap() as usize;
                assert_eq!(choices.len(), 4);
                assert!(q.explanation.is_some());
                for (j, e) in ex.iter().enumerate() {
                    assert_eq!(e.is_none(), j == answer, "giải thích cho từng đáp án sai, đáp án để trống");
                }
            }
            _ => assert!(q.rubric.as_ref().unwrap().len() >= 2, "ít nhất 2 ý barem"),
        }
    }
    assert!(p.questions[4].prompt.contains("5–7 dòng"));
    let ids: std::collections::HashSet<_> = p.questions.iter().map(|q| q.id).collect();
    assert_eq!(ids.len(), 5);
    check(&p).expect("tệp nháp qua bước kiểm của lệnh nạp");
    // Siêu dữ liệu lấy từ phần đầu tệp, slug từ tên tệp.
    assert_eq!((p.slug.as_str(), p.genre.as_str(), p.grade, p.license.as_str()), ("rung-ngap-man", "thong_tin", 9, "original"));

    // Chạy lại không ghi đè tệp nháp sẵn có (trừ khi --force).
    let again = draft_file(Some(&gateway), &fixture(), &out, false).await.unwrap_err().to_string();
    assert!(again.contains("--force"), "{again}");
    draft_file(Some(&gateway), &fixture(), &out, true).await.unwrap();
    std::fs::remove_dir_all(out).ok();
}

#[tokio::test]
async fn tc_032_3_may_tra_4_cau_thi_bao_loi_va_khong_ghi_tep() {
    let mut four = five();
    four.remove(3); // không có câu thông hiểu trả lời ngắn
    let (gateway, calls, seen) = scripted(vec![json!({ "cau": four }).to_string()]);
    let out = temp_dir();
    let err = draft_file(Some(&gateway), &fixture(), &out, false).await.unwrap_err().to_string();
    assert!(err.contains("thiếu: thông hiểu, trả lời ngắn"), "{err}");
    assert_eq!(calls.load(Ordering::SeqCst), 2, "thử lại đúng 1 lần");
    assert!(seen.lock().unwrap()[1].contains("LẦN TRƯỚC CÒN THIẾU HOẶC SAI"), "lần hai gửi kèm ô còn thiếu");
    assert!(!out.join("rung-ngap-man.json").exists(), "không ghi tệp");
    std::fs::remove_dir_all(out).ok();
}

#[tokio::test]
async fn thu_lai_mot_lan_kem_o_thieu_roi_thanh_cong() {
    let mut four = five();
    four.remove(4);
    let (gateway, calls, seen) = scripted(vec![json!({ "cau": four }).to_string(), Value::Array(five()).to_string()]);
    let out = temp_dir();
    let (_, d) = draft_file(Some(&gateway), &fixture(), &out, false).await.unwrap();
    assert_eq!((d.attempts, calls.load(Ordering::SeqCst)), (2, 2));
    assert!(seen.lock().unwrap()[1].contains("thiếu: vận dụng, trả lời ngắn"));
    // Căn cứ đổi từ số câu thành trích dẫn của chính câu đó.
    assert_eq!(d.passage.questions[0].evidence[0], "Rừng ngập mặn là kiểu rừng mọc ở vùng đất bùn ven biển và cửa sông, nơi nước triều lên xuống mỗi ngày.");
    std::fs::remove_dir_all(out).ok();
}

#[tokio::test]
async fn chua_cau_hinh_mo_hinh() {
    let out = temp_dir();
    let err = draft_file(None, &fixture(), &out, false).await.unwrap_err().to_string();
    assert!(err.contains("chưa cấu hình mô hình ngôn ngữ"), "{err}");
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "không ghi tệp nào");
    std::fs::remove_dir_all(out).ok();
}

fn write_source(dir: &Path, slug: &str, license: &str, body: &str) -> PathBuf {
    let path = dir.join(format!("{slug}.txt"));
    std::fs::write(&path, format!("---\ntitle: Thử\nauthor: Nhóm ReadClue\nsource: Nhóm tự viết\nlicense: {license}\nlicense_note: Nhóm tự viết.\ngenre: truyen\ngrade: 7\n---\n{body}\n")).unwrap();
    path
}

#[tokio::test]
async fn van_ban_qua_dai_hoac_giay_phep_sai_bi_tu_choi_truoc_khi_goi_mo_hinh() {
    let src = temp_dir();
    let out = temp_dir();
    let (gateway, calls, _) = scripted(vec![Value::Array(five()).to_string()]);

    let long = "Biển hôm nay lặng sóng và trời trong xanh. ".repeat(input_limit() / 40 + 10);
    let err = draft_file(Some(&gateway), &write_source(&src, "qua-dai", "original", &long), &out, false).await.unwrap_err().to_string();
    assert!(err.contains("quá giới hạn đầu vào") && err.contains(&input_limit().to_string()), "{err}");

    let err = draft_file(Some(&gateway), &write_source(&src, "giay-phep-sai", "copyright", "Một câu."), &out, false).await.unwrap_err().to_string();
    assert!(err.contains("giấy phép"), "{err}");

    assert_eq!(calls.load(Ordering::SeqCst), 0, "không gọi mô hình");
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    std::fs::remove_dir_all(src).ok();
    std::fs::remove_dir_all(out).ok();
}

#[tokio::test]
async fn van_ban_co_ho_ten_mo_hinh_chi_thay_cho_giu() {
    let src = temp_dir();
    let out = temp_dir();
    let body = "Bạn Nguyễn Văn An sống ở một làng chài ven biển.\nMỗi sáng, An theo bố ra biển kéo lưới.\nBiển hôm ấy lặng sóng.\nCả làng vui vì mẻ cá đầy.\nAn thầm cảm ơn biển cả.";
    let gateway = fake_gateway();
    let (path, d) = draft_file(Some(&gateway), &write_source(&src, "lang-chai", "original", body), &out, false).await.unwrap();
    for sent in &d.prompts_sent {
        assert!(!sent.contains("Nguyễn Văn An"), "mô hình thấy họ tên: {sent}");
        assert!(sent.contains("[TEN_") || sent.contains("[HO_TEN_"), "phải có chỗ giữ thay họ tên: {sent}");
    }
    // Mô hình giả chép câu căn cứ (có chỗ giữ) vào phương án đúng; tệp nháp ghi lại họ tên gốc.
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.contains("Nguyễn Văn An") && !written.contains("TEN_"), "{written}");
    std::fs::remove_dir_all(src).ok();
    std::fs::remove_dir_all(out).ok();
}

// ---------- `draft-content --exam` (add-exam-style) ----------

fn content_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content")
}

fn khung(code: &str) -> (ExamTemplate, Taxonomy) {
    let raw = std::fs::read_to_string(content_dir().join(format!("exams/templates/{code}.json"))).unwrap();
    (ExamTemplate::parse(&raw).unwrap(), Taxonomy::read(&content_dir().join("taxonomy/question-types.json")).unwrap())
}

/// Văn bản nguồn lấy từ chính đề nháp trong kho, để độ dài và thể loại đúng khung.
fn poem_source(dir: &Path, exam: &str, extra: &str) -> PathBuf {
    let file: Value = serde_json::from_str(&std::fs::read_to_string(content_dir().join(format!("exams/{exam}.json"))).unwrap()).unwrap();
    let p = &file["van_ban"][0]["passage"];
    let text = |k: &str| p[k].as_str().unwrap().to_string();
    let path = dir.join("de-thu.txt");
    std::fs::write(&path, format!(
        "---\ntitle: {}\nauthor: Nhóm ReadClue\nsource: Nhóm tự viết\nlicense: original\nlicense_note: Nhóm tự viết.\ngenre: {}\ngrade: {}\n---\n{}{extra}\n",
        text("title"), text("genre"), p["grade"], text("body"),
    )).unwrap();
    path
}

#[tokio::test]
async fn soan_de_dung_so_cau_muc_diem_cua_khung_va_toan_tu_luan() {
    for (code, exam, n) in [("ha-noi-2026", "ha-noi-2026-de-01", 5), ("cuoi-ki-1-lop-7-2026", "cuoi-ki-1-lop-7-de-01", 7)] {
        let (src, out) = (temp_dir(), temp_dir());
        let (t, tax) = khung(code);
        let (path, attempts) = draft_exam_file(Some(&fake_gateway()), &t, &tax, &poem_source(&src, exam, ""), &out, false).await.unwrap();
        assert_eq!(attempts, 1, "{code}");
        let file: ExamFile = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        file.check(&t).unwrap();
        assert!(exam_style::problems(&t, &file).is_empty());
        assert_eq!(file.cau.len(), n);
        for (q, part) in file.cau.iter().zip(&t.cau) {
            assert_eq!((q.so, q.question.kind.as_str(), q.question.skill.as_str()), (part.so, "short", part.muc.as_str()));
            assert!(part.dang.contains(q.dang.as_ref().unwrap()));
            assert!(q.review.is_none() && q.origin.as_deref() == Some("ai") && q.id.is_some(), "luôn là nháp chờ duyệt");
        }
        let again = draft_exam_file(Some(&fake_gateway()), &t, &tax, &poem_source(&src, exam, ""), &out, false).await.unwrap_err().to_string();
        assert!(again.contains("--force"), "{again}");
        std::fs::remove_dir_all(src).ok();
        std::fs::remove_dir_all(out).ok();
    }
}

#[tokio::test]
async fn de_thieu_cau_thi_thu_lai_roi_bao_loi_va_khong_ghi_tep() {
    let (src, out) = (temp_dir(), temp_dir());
    let (t, tax) = khung("ha-noi-2026");
    let input = poem_source(&src, "ha-noi-2026-de-01", "");
    let (gateway, calls, seen) = scripted(vec![json!({ "cau": [] }).to_string()]);
    let err = draft_exam_file(Some(&gateway), &t, &tax, &input, &out, false).await.unwrap_err().to_string();
    assert!(err.contains("thiếu câu 5 (vận dụng)"), "{err}");
    assert_eq!(calls.load(Ordering::SeqCst), 2, "thử lại đúng 1 lần");
    let seen = seen.lock().unwrap();
    assert!(seen[0].contains("KHUNG ĐỀ") && seen[0].contains("câu 1 | nhận biết |"), "{}", seen[0]);
    assert!(seen[1].contains("LẦN TRƯỚC CÒN SAI"), "lần hai gửi kèm chỗ sai");
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "không ghi tệp");
    std::fs::remove_dir_all(src).ok();
    std::fs::remove_dir_all(out).ok();
}

#[tokio::test]
async fn van_ban_qua_ngan_bi_chan_truoc_khi_goi_mo_hinh() {
    let (src, out) = (temp_dir(), temp_dir());
    let (t, tax) = khung("ha-noi-2026");
    let path = src.join("ngan.txt");
    std::fs::write(&path, "---\ntitle: Ngắn\nauthor: Nhóm ReadClue\nsource: Nhóm tự viết\nlicense: original\nlicense_note: Nhóm tự viết.\ngenre: tho\ngrade: 9\n---\nMột dòng thơ ngắn\nHai dòng thơ ngắn\n").unwrap();
    let (gateway, calls, _) = scripted(vec!["{}".into()]);
    let err = draft_exam_file(Some(&gateway), &t, &tax, &path, &out, false).await.unwrap_err().to_string();
    assert!(err.contains("không hợp khung ha-noi-2026"), "{err}");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    std::fs::remove_dir_all(src).ok();
    std::fs::remove_dir_all(out).ok();
}
