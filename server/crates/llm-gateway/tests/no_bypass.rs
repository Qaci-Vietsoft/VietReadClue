//! Bài kiểm canh bất biến "chỉ có một đường tới mô hình ngôn ngữ".
//!
//! Hai lớp bảo vệ:
//!
//! 1. **Trình biên dịch.** `SealedPrompt::seal` là `pub(crate)`, nên mã ngoài crate
//!    `llm-gateway` không dựng được tham số để gọi `ModelProvider::complete`. Bài kiểm
//!    `the_seal_stays_private` fail nếu ai đó mở hàm tạo đó ra công khai.
//! 2. **Rà soát mã nguồn cả workspace.** Trong chính crate này thì `seal` lại gọi được,
//!    nên `only_the_gateway_reaches_a_model` quét toàn bộ `*.rs` của workspace và fail nếu
//!    có chỗ thứ hai niêm phong lời nhắc hoặc gọi `.complete(`.
//!
//! Hai bài kiểm cuối kiểm hành vi: lớp che hỏng thì không byte nào rời hệ thống, và nhà
//! cung cấp chỉ bao giờ thấy văn bản đã che.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use llm_gateway::{
    DeterministicFakeProvider, Gateway, GatewayError, ModelProvider, ModelReply, ProviderError,
    SealedPrompt, Task,
};
use pii_shield::ShieldSession;

/// Thư mục gốc của workspace Rust (`vietnotion/`).
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/llm-gateway nằm trong workspace")
        .to_path_buf()
}

/// Chỗ duy nhất được phép niêm phong lời nhắc và gọi mô hình.
const SINGLE_CALL_SITE: &str = "crates/llm-gateway/src/gateway.rs";

/// Những tệp chỉ *nói về* bất biến chứ không gọi mô hình: chính bài kiểm này.
const ALLOWED_MENTIONS: &[&str] = &["crates/llm-gateway/tests/no_bypass.rs"];

/// Toàn bộ mô-đun của crate `llm-gateway`. Chỉ mã trong crate này gọi được
/// `SealedPrompt::seal`, nên **mỗi tệp mới thêm vào đây là một đường đi vòng tiềm năng**.
/// Danh sách này cố tình cứng: thêm một mô-đun thì bài kiểm fail, buộc người thêm phải
/// nghĩ lại về bất biến thay vì lặng lẽ mở một cửa thứ hai.
const GATEWAY_MODULES: &[&str] = &[
    "fake.rs",
    "gateway.rs",
    "lib.rs",
    "local_model.rs",
    "provider.rs",
    "sealed.rs",
    "vendor.rs",
];

/// Thư viện khách HTTP: đường ra Internet. Lớp che định danh chỉ có nghĩa khi mọi byte ra
/// ngoài đều đi qua một nhà cung cấp mô hình, mà nhà cung cấp chỉ nhận [`SealedPrompt`].
/// Một crate khác kéo về một trong những thư viện này là đã mở được đường ra riêng.
const HTTP_CLIENTS: &[&str] = &[
    "reqwest",
    "ureq",
    "isahc",
    "surf",
    "curl",
    "hyper-tls",
    "hyper-util",
    "awc",
    "tonic",
    "async-openai",
    "aws-sdk",
];

/// Bỏ các dòng chú thích để việc rà soát không bắt nhầm phần tài liệu *nói về* bất biến.
fn without_comments(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Đếm số lần gọi phương thức `complete` — cả `x.complete(`, `Trait::complete(` và các
/// dạng có khoảng trắng hay xuống dòng ở giữa. Phần *định nghĩa* (`fn complete(`) không
/// tính, vì định nghĩa một nhà cung cấp là chuyện bình thường; chỉ *gọi* mới là cửa ra.
fn count_complete_calls(source: &str) -> usize {
    let code = without_comments(source);
    let bytes = code.as_bytes();
    let mut count = 0;
    let mut from = 0;
    while let Some(found) = code[from..].find("complete") {
        let at = from + found;
        from = at + "complete".len();

        let before = code[..at].trim_end();
        let is_call_syntax = before.ends_with('.') || before.ends_with("::");
        let is_definition = before.ends_with("fn");
        let after = code[from..].trim_start();
        // Tên dài hơn (`completed`, `complete_all`) không phải phương thức này.
        let whole_word = !bytes
            .get(from)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');

        if whole_word && !is_definition && is_call_syntax && after.starts_with('(') {
            count += 1;
        }
    }
    count
}

fn rust_sources(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if path.is_dir() {
                if name != "target" && name != ".git" {
                    walk(&path, out);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out.sort();
    out
}

#[test]
fn the_seal_stays_private() {
    let source =
        std::fs::read_to_string(workspace_root().join("crates/llm-gateway/src/sealed.rs")).unwrap();
    assert!(
        source.contains("pub(crate) fn seal("),
        "SealedPrompt::seal phải là pub(crate): đó là thứ chặn mọi đường đi vòng"
    );
    assert!(
        !source.contains("pub fn seal("),
        "mở SealedPrompt::seal ra công khai là mở một đường gọi mô hình không qua lớp che"
    );
    assert!(
        source.contains("pub(crate) fn into_masked_text("),
        "chỉ gateway được đọc câu trả lời, để đầu ra buộc phải qua bước khôi phục"
    );
    // Trường `masked` phải kín: lộ nó ra là dựng được SealedPrompt bằng cú pháp struct.
    assert!(
        !source.contains("pub masked"),
        "trường văn bản của SealedPrompt phải kín"
    );
}

#[test]
fn only_the_gateway_reaches_a_model() {
    let root = workspace_root();
    let mut offenders = Vec::new();
    let mut call_sites = 0usize;

    for path in rust_sources(&root) {
        let relative = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if ALLOWED_MENTIONS.contains(&relative.as_str()) {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let seals = without_comments(&source)
            .matches("SealedPrompt::seal")
            .count();
        let completes = count_complete_calls(&source);
        if relative == SINGLE_CALL_SITE {
            call_sites = seals;
            assert_eq!(seals, 1, "{relative}: chỉ được niêm phong lời nhắc một chỗ");
            assert_eq!(completes, 1, "{relative}: chỉ được gọi mô hình một chỗ");
            continue;
        }
        if seals > 0 || completes > 0 {
            offenders.push(relative);
        }
    }

    assert_eq!(
        call_sites, 1,
        "không tìm thấy chỗ gọi mô hình trong {SINGLE_CALL_SITE} — bài kiểm này đã mất mục tiêu canh"
    );
    assert!(
        offenders.is_empty(),
        "có đường gọi mô hình không qua gateway: {offenders:?}"
    );
}

#[test]
fn the_mask_step_runs_before_the_seal() {
    let source = std::fs::read_to_string(workspace_root().join(SINGLE_CALL_SITE)).unwrap();
    let mask = source
        .find("self.shield.mask(")
        .expect("gateway phải che trước");
    let seal = source
        .find("SealedPrompt::seal(")
        .expect("gateway phải niêm phong");
    assert!(
        mask < seal,
        "bước che định danh phải đứng trước bước niêm phong lời nhắc"
    );
}

#[test]
fn every_module_of_the_gateway_is_accounted_for() {
    let dir = workspace_root().join("crates/llm-gateway/src");
    let mut found: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    assert_eq!(
        found, GATEWAY_MODULES,
        "mô-đun mới trong llm-gateway: chỉ mã ở đây niêm phong được lời nhắc, nên hãy đọc \
         lại bất biến rồi mới thêm tệp vào GATEWAY_MODULES"
    );
}

#[test]
fn the_provider_boundary_only_accepts_a_sealed_prompt() {
    let source =
        std::fs::read_to_string(workspace_root().join("crates/llm-gateway/src/provider.rs"))
            .unwrap();
    let code = without_comments(&source);
    let trait_body = code
        .split_once("pub trait ModelProvider")
        .expect("ranh giới tới mô hình phải là trait ModelProvider")
        .1;
    let trait_body = &trait_body[..trait_body.find('}').expect("thân trait")];

    assert_eq!(
        trait_body.matches("fn ").count(),
        1,
        "ranh giới tới mô hình chỉ được có đúng một phương thức: {trait_body}"
    );
    assert!(
        trait_body.contains("prompt: SealedPrompt"),
        "phương thức duy nhất phải nhận SealedPrompt: {trait_body}"
    );
    for raw in ["&str", "String", "&[u8]", "Vec<u8>"] {
        assert!(
            !trait_body.contains(raw),
            "ranh giới tới mô hình không được nhận văn bản thô ({raw}): {trait_body}"
        );
    }
}

#[test]
fn the_gateway_builds_its_own_shield_and_nobody_can_swap_it() {
    let source = std::fs::read_to_string(workspace_root().join(SINGLE_CALL_SITE)).unwrap();
    let code = without_comments(&source);
    assert!(
        code.contains("shield: PiiShield::new()"),
        "gateway phải tự dựng lớp che đầy đủ"
    );

    // Không hàm nào của gateway được *nhận* một lớp che từ bên ngoài: nếu có, một Gateway
    // "không che gì" (ví dụ với NoopUncertainRecognizer) sẽ dựng được và bất biến mất
    // sạch. Trường `shield: PiiShield` trong struct thì không sao — nó kín và do
    // `Gateway::new` tự dựng.
    let mut from = 0;
    while let Some(found) = code[from..].find("fn ") {
        let at = from + found;
        from = at + 3;
        let end = code[at..]
            .find(['{', ';'])
            .map(|offset| at + offset)
            .unwrap_or(code.len());
        let signature = &code[at..end];
        for injected in ["PiiShield", "UncertainRecognizer"] {
            assert!(
                !signature.contains(injected),
                "gateway không được nhận lớp che qua tham số (`{injected}`): {signature}"
            );
        }
    }
}

/// Ngoài gateway, chỉ `llm-gateway` được dùng khách HTTP để gọi mô hình.
const GATEWAY_CLIENT: &str = "reqwest";

/// Ngoại lệ duy nhất, có chủ ý (T27, `platform/teacher-accounts`): máy chủ tải khoá công khai
/// của Google để kiểm ID token khi giáo viên đăng nhập. Chỉ được làm đúng việc đó, ở đúng một
/// tệp; [`key_fetch_stays_a_single_fixed_get`] canh điều kiện này.
const KEY_FETCH_CRATE: &str = "readclue-server";
const KEY_FETCH_CLIENT: &str = "reqwest";
const KEY_FETCH_FILE: &str = "crates/readclue-server/src/google_keys.rs";
/// Ngoại lệ thứ hai: máy đọc và máy nghe tự chạy, chỉ nối tới máy trong mạng riêng (tiếng không che được như chữ).
const VOICE_FILE: &str = "crates/readclue-server/src/voice.rs";
const KEY_FETCH_URL_LINE: &str =
    "\"https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com\";";

#[test]
fn no_crate_can_open_its_own_way_out() {
    let root = workspace_root();
    let mut offenders = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        let manifest = entry.path().join("Cargo.toml");
        let Ok(source) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().to_string();
        for client in HTTP_CLIENTS {
            // Gateway là nơi duy nhất được nói chuyện với mô hình; khách HTTP của nó chỉ dùng
            // trong `local_model.rs` và chỉ gửi SealedPrompt (xem `local_model_only_sends_the_sealed_prompt`).
            if name == "llm-gateway" && *client == GATEWAY_CLIENT {
                continue;
            }
            // Máy chủ chỉ được dùng khách HTTP để tải khoá Google (xem `key_fetch_stays_a_single_fixed_get`).
            if name == KEY_FETCH_CRATE && *client == KEY_FETCH_CLIENT {
                continue;
            }
            if source.lines().any(|line| {
                let line = line.trim_start();
                !line.starts_with('#') && line.starts_with(client)
            }) {
                offenders.push(format!("{name}: {client}"));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "văn bản chỉ được rời hệ thống qua nhà cung cấp mô hình (chỉ nhận SealedPrompt); \
         một khách HTTP riêng là một đường ra không qua lớp che: {offenders:?}"
    );
}

struct CountingProvider {
    calls: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl ModelProvider for CountingProvider {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.seen
            .lock()
            .unwrap()
            .push(prompt.masked_text().to_string());
        Ok(ModelReply::new(prompt.masked_text()))
    }
}

#[tokio::test]
async fn a_provider_only_ever_sees_masked_text() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let gateway = Gateway::new(
        Arc::new(CountingProvider {
            calls: Arc::new(AtomicUsize::new(0)),
            seen: seen.clone(),
        }),
        Duration::from_secs(5),
    );
    let mut session = ShieldSession::new();
    let raw = "Nguyễn Văn An, CCCD 001301012345, SĐT 0912345678, an.nguyen@vidu.vn, xe 30A-123.45.";

    let completion = gateway
        .send(&mut session, Task::Summarize, raw)
        .await
        .unwrap();

    for sent in seen.lock().unwrap().iter() {
        for secret in [
            "Nguyễn Văn An",
            "001301012345",
            "0912345678",
            "an.nguyen@vidu.vn",
            "30A-123.45",
        ] {
            assert!(!sent.contains(secret), "định danh lọt ra ngoài: {secret}");
        }
    }
    // Khôi phục ở đầu ra trả lại đúng giá trị gốc cho người có quyền xem nguồn.
    assert!(completion.text.contains("Nguyễn Văn An"));
    assert!(completion.text.contains("0912345678"));
    assert_eq!(completion.prompt_sent, seen.lock().unwrap()[0]);
}

#[tokio::test]
async fn a_dead_session_sends_nothing() {
    let calls = Arc::new(AtomicUsize::new(0));
    let gateway = Gateway::new(
        Arc::new(CountingProvider {
            calls: calls.clone(),
            seen: Arc::new(Mutex::new(Vec::new())),
        }),
        Duration::from_secs(5),
    );
    let mut session = ShieldSession::new();
    session.end();

    let error = gateway
        .send(&mut session, Task::Summarize, "CCCD 001301012345")
        .await
        .expect_err("phiên đã kết thúc thì không được gửi gì");

    assert!(matches!(error, GatewayError::Shield(_)));
    assert!(!error.text_left_the_system());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(gateway.bytes_sent(), 0);
    assert_eq!(gateway.calls_sent(), 0);
}

#[tokio::test]
async fn the_fake_provider_is_deterministic() {
    let gateway = Gateway::new(Arc::new(DeterministicFakeProvider), Duration::from_secs(5));
    let text = "# Tiêu đề\n- Mục một\n- Mục hai";
    let mut first = ShieldSession::new();
    let mut second = ShieldSession::new();
    let task = || Task::Translate {
        target_language: "en".to_string(),
    };

    let a = gateway.send(&mut first, task(), text).await.unwrap();
    let b = gateway.send(&mut second, task(), text).await.unwrap();

    assert_eq!(a.text, b.text);
    assert_eq!(a.text.lines().count(), 3);
}

/// Đối số của mọi lời gọi `.<method>(` trong mã (đã bỏ chú thích).
fn call_arguments<'a>(code: &'a str, method: &str) -> Vec<&'a str> {
    let needle = format!(".{method}(");
    code.match_indices(&needle)
        .map(|(at, _)| {
            let rest = &code[at + needle.len()..];
            rest[..rest.find(')').unwrap_or(rest.len())].trim()
        })
        .collect()
}

#[test]
fn local_model_only_sends_the_sealed_prompt() {
    let root = workspace_root();
    let dir = root.join("crates/llm-gateway/src");
    for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let code = without_comments(&std::fs::read_to_string(entry.path()).unwrap());
        if name != "local_model.rs" {
            assert!(!code.contains("reqwest"), "{name}: chỉ local_model.rs được dùng khách HTTP");
        }
    }
    let code = without_comments(&std::fs::read_to_string(dir.join("local_model.rs")).unwrap());
    assert_eq!(
        call_arguments(&code, "post"),
        vec!["self.url(\"chat\""],
        "chỉ POST tới điểm cuối sinh chữ cố định"
    );
    assert_eq!(call_arguments(&code, "get"), vec!["self.url(\"status\""]);
    // Mọi địa chỉ đều dựng từ `base` do người vận hành đặt, qua đúng năm chuỗi cố định này.
    for url in ["{}/v1/chat/completions", "{}/health", "{}/messages", "{}/chat/completions", "{}/models"] {
        assert!(code.contains(&format!("format!(\"{url}\", self.base)")), "thiếu địa chỉ {url}");
    }
    assert_eq!(code.matches("format!(\"{}/").count(), 5, "không có địa chỉ nào khác");
    // Khoá API chỉ đi ra bằng Authorization: Bearer (Claude: x-api-key) tới chính địa chỉ đó.
    assert_eq!(code.matches("bearer_auth").count(), 1);
    assert_eq!(
        call_arguments(&code, "header"),
        vec!["\"x-api-key\", key", "\"anthropic-version\", \"2023-06-01\""],
        "không gửi header nào khác"
    );
    // Phần theo hãng chỉ dựng và đọc JSON: không tự niêm phong, không tự đọc văn bản đã che.
    let vendor = without_comments(&std::fs::read_to_string(dir.join("vendor.rs")).unwrap());
    for banned in ["SealedPrompt", "masked_text", "ModelReply"] {
        assert!(!vendor.contains(banned), "vendor.rs không được dùng {banned}");
    }
    // Văn bản người dùng chỉ đi ra qua SealedPrompt.
    assert_eq!(code.matches("masked_text()").count(), 1, "chỉ một chỗ đọc văn bản đã che");
    assert!(code.contains("prompt: SealedPrompt"), "complete phải nhận SealedPrompt");
    for method in ["put", "patch", "delete", "multipart", "form", "query"] {
        assert!(call_arguments(&code, method).is_empty(), "local_model.rs không được gọi `.{method}(`");
    }
    assert!(code.contains(".no_proxy()"), "không đi qua proxy");
}

#[test]
fn key_fetch_stays_a_single_fixed_get() {
    let root = workspace_root();

    // 1. Trong máy chủ, chỉ một tệp được nhắc tới khách HTTP (kể cả `src/bin`, `tests`).
    let mentions: Vec<String> = rust_sources(&root.join("crates").join(KEY_FETCH_CRATE))
        .into_iter()
        .filter(|path| {
            let source = std::fs::read_to_string(path).unwrap_or_default();
            without_comments(&source).contains(KEY_FETCH_CLIENT)
        })
        .map(|path| path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(
        mentions,
        vec![KEY_FETCH_FILE.to_string(), VOICE_FILE.to_string()],
        "chỉ {KEY_FETCH_FILE} và {VOICE_FILE} được dùng {KEY_FETCH_CLIENT}: mọi đường ra mạng khác của máy chủ phải qua llm-gateway"
    );
    // Máy đọc, máy nghe: chỉ nối tới máy trong mạng riêng, không theo chuyển hướng, không qua proxy.
    let voice = without_comments(&std::fs::read_to_string(root.join(VOICE_FILE)).unwrap());
    for must in ["is_some_and(is_own_host)", "Policy::none()", ".no_proxy()"] {
        assert!(voice.contains(must), "{VOICE_FILE} thiếu chốt {must}");
    }

    // 2. Tệp đó chỉ GET đúng địa chỉ khoá cố định của Google, không gửi dữ liệu nào đi.
    let source = std::fs::read_to_string(root.join(KEY_FETCH_FILE)).unwrap();
    let code = without_comments(&source);
    assert!(code.contains(KEY_FETCH_URL_LINE), "địa chỉ khoá phải là hằng số cố định của Google");
    assert_eq!(
        code.matches("https://").count(),
        1,
        "{KEY_FETCH_FILE} chỉ được có đúng một địa chỉ"
    );
    assert_eq!(
        call_arguments(&code, "get")
            .into_iter()
            .filter(|argument| *argument != "kid")
            .collect::<Vec<_>>(),
        vec!["GOOGLE_JWKS"],
        "chỉ được một yêu cầu GET tới GOOGLE_JWKS (`.get(kid)` là tra bảng khoá trong bộ nhớ)"
    );
    for method in [
        "post", "put", "patch", "delete", "head", "request", "body", "query", "form", "header",
        "headers", "bearer_auth", "basic_auth", "multipart",
    ] {
        assert!(
            call_arguments(&code, method).is_empty(),
            "{KEY_FETCH_FILE} không được gọi `.{method}(`: không gửi dữ liệu nào ra ngoài"
        );
    }
    assert!(
        call_arguments(&code, "json").iter().all(|argument| argument.is_empty()),
        "chỉ được đọc JSON trả về (`.json()`), không gửi JSON đi"
    );
    assert!(!code.contains("reqwest::get("), "không dùng lối tắt reqwest::get");
}
