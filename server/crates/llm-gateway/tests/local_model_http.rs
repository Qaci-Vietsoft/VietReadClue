//! `LocalModelProvider` nói chuyện với một cổng chuẩn OpenAI giả chạy trên máy (không ra mạng):
//! chế độ JSON, gửi lại khi cổng không nhận `response_format`, lỗi tạm 429/503 phân biệt được với
//! lỗi mô hình, và đọc được phản hồi kiểu Gemini có `extra_content`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use llm_gateway::{Gateway, GatewayError, LocalModelProvider, ProviderError, Task, Vendor};
use pii_shield::ShieldSession;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Một yêu cầu cổng giả đã nhận.
#[derive(Debug, Clone)]
struct Seen {
    path: String,
    authorization: String,
    /// Phần đầu yêu cầu, chữ thường.
    head: String,
    body: Value,
}

/// Cổng giả: trả lần lượt các phản hồi viết sẵn `(mã, thân)`, ghi lại mọi yêu cầu.
async fn fake_endpoint(replies: Vec<(u16, Value)>) -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1beta/openai", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    tokio::spawn(async move {
        for (status, reply) in replies {
            let Ok((mut socket, _)) = listener.accept().await else { return };
            let mut raw = Vec::new();
            let mut buf = [0u8; 4096];
            let (head_len, content_length) = loop {
                let n = socket.read(&mut buf).await.unwrap();
                raw.extend_from_slice(&buf[..n]);
                if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&raw[..at]).to_lowercase();
                    let length = head
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length:"))
                        .map_or(0, |v| v.trim().parse::<usize>().unwrap());
                    break (at + 4, length);
                }
            };
            while raw.len() < head_len + content_length {
                let n = socket.read(&mut buf).await.unwrap();
                raw.extend_from_slice(&buf[..n]);
            }
            let head = String::from_utf8_lossy(&raw[..head_len]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or_default().to_string();
            let authorization = head
                .lines()
                .find_map(|line| line.to_lowercase().starts_with("authorization:").then(|| line[14..].trim().to_string()))
                .unwrap_or_default();
            let body = serde_json::from_slice(&raw[head_len..head_len + content_length]).unwrap_or(Value::Null);
            log.lock().unwrap().push(Seen { path, authorization, head: head.to_lowercase(), body });
            let text = reply.to_string();
            let response = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                text.len()
            );
            socket.write_all(response.as_bytes()).await.unwrap();
            socket.shutdown().await.ok();
        }
    });
    (base, seen)
}

fn gemini_reply(content: &str) -> Value {
    json!({
        "choices": [{"index": 0, "finish_reason": "stop",
                     "message": {"role": "assistant", "content": content,
                                 "extra_content": {"google": {"thought_signature": "c2ln"}}}}],
        "model": "gemini-3.1-flash-lite", "object": "chat.completion",
        "usage": {"completion_tokens": 30, "prompt_tokens": 200, "total_tokens": 230},
    })
}

fn gateway(base: &str) -> Gateway {
    vendor_gateway(Vendor::Other, base)
}

fn vendor_gateway(vendor: Vendor, base: &str) -> Gateway {
    let provider = LocalModelProvider::new(vendor, base, "gemini-3.1-flash-lite").unwrap().with_api_key("khoa-thu");
    Gateway::new(Arc::new(provider), Duration::from_secs(10))
}

const GRADE_PROMPT: &str = "CÂU HỎI: Hình ảnh nói lên điều gì?\n\nRUBRIC (các ý cần có, theo thứ tự):\n1. Ý một\n\nTRẢ LỜI CỦA HỌC SINH:\nEm sđt 0912345678, người phụ nữ thủy chung.\n\nVĂN BẢN:\nThân em vừa trắng lại vừa tròn";

#[tokio::test]
async fn cham_gui_che_do_json_va_doc_phan_hoi_gemini() {
    let (base, seen) = fake_endpoint(vec![(200, gemini_reply(r#"{"y": [{"dat": true, "trich": "[SDT_1]"}], "nhan_xet": "", "goi_y": ""}"#))]).await;
    let mut session = ShieldSession::new();
    let done = gateway(&base).send(&mut session, Task::Grade, GRADE_PROMPT).await.unwrap();

    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].path, "/v1beta/openai/chat/completions");
    assert_eq!(seen[0].authorization, "Bearer khoa-thu");
    assert_eq!(seen[0].body["response_format"], json!({"type": "json_object"}));
    assert_eq!(seen[0].body["model"], "gemini-3.1-flash-lite");
    assert_eq!(seen[0].body["max_tokens"], 700);
    let sent = seen[0].body["messages"][1]["content"].as_str().unwrap();
    assert!(sent.contains("[SDT_1]") && !sent.contains("0912345678"), "chỉ chỗ giữ rời hệ thống: {sent}");
    assert_eq!(sent, done.prompt_sent);
    // Chỗ giữ trong câu trả lời được khôi phục về số gốc.
    assert!(done.text.contains("0912345678"), "{}", done.text);
}

#[tokio::test]
async fn cong_khong_nhan_response_format_thi_gui_lai_mot_lan() {
    let (base, seen) = fake_endpoint(vec![
        (400, json!({"error": {"message": "response_format không hỗ trợ"}})),
        (200, gemini_reply(r#"{"cau": []}"#)),
    ])
    .await;
    let mut session = ShieldSession::new();
    let done = gateway(&base).send(&mut session, Task::DraftQuestions, "[0] Câu một.").await.unwrap();
    assert_eq!(done.text, r#"{"cau": []}"#);
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 2, "gửi lại đúng một lần");
    assert!(seen[0].body.as_object().unwrap().contains_key("response_format"));
    assert!(!seen[1].body.as_object().unwrap().contains_key("response_format"));
    assert_eq!(seen[0].body["messages"], seen[1].body["messages"]);
}

#[tokio::test]
async fn hai_lan_400_thi_bao_loi_mo_hinh_khong_gui_them() {
    let (base, seen) = fake_endpoint(vec![(400, json!({})), (400, json!({})), (200, gemini_reply("{}"))]).await;
    let mut session = ShieldSession::new();
    let error = gateway(&base).send(&mut session, Task::Grade, GRADE_PROMPT).await.unwrap_err();
    assert!(!error.is_temporary());
    assert!(matches!(error, GatewayError::Provider(ProviderError::Failed(_))), "{error}");
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn viec_khong_can_json_khong_gui_lai_khi_400() {
    let (base, seen) = fake_endpoint(vec![(400, json!({})), (200, gemini_reply("x"))]).await;
    let mut session = ShieldSession::new();
    assert!(gateway(&base).send(&mut session, Task::Summarize, "Một đoạn.").await.is_err());
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(!seen[0].body.as_object().unwrap().contains_key("response_format"));
}

#[tokio::test]
async fn qua_tai_503_va_429_la_loi_tam_khong_lo_khoa() {
    for status in [503u16, 429] {
        let (base, seen) = fake_endpoint(vec![(status, json!({"error": {"code": status, "status": "UNAVAILABLE"}}))]).await;
        let mut session = ShieldSession::new();
        let error = gateway(&base).send(&mut session, Task::Grade, GRADE_PROMPT).await.unwrap_err();
        assert!(error.is_temporary(), "{status}: {error}");
        assert!(matches!(error, GatewayError::Provider(ProviderError::Overloaded { status: s }) if s == status));
        let message = error.to_string();
        assert!(message.contains(&status.to_string()));
        assert!(!message.contains("khoa-thu"), "lời báo lỗi không được chứa khoá");
        assert_eq!(seen.lock().unwrap().len(), 1, "lỗi tạm không tự gửi lại");
    }
}

#[tokio::test]
async fn phan_hoi_rong_la_loi_mo_hinh() {
    let (base, _) = fake_endpoint(vec![(200, json!({"choices": [{"message": {"role": "assistant", "content": null}}]}))]).await;
    let mut session = ShieldSession::new();
    let error = gateway(&base).send(&mut session, Task::Grade, GRADE_PROMPT).await.unwrap_err();
    assert!(!error.is_temporary());
}

#[tokio::test]
async fn moi_hang_goi_dung_duong_va_dung_khoa() {
    let claude = json!({"content": [{"type": "thinking", "thinking": ""}, {"type": "text", "text": "{}"}], "stop_reason": "end_turn"});
    for (vendor, path) in [
        (Vendor::Local, "/v1beta/openai/v1/chat/completions"),
        (Vendor::Claude, "/v1beta/openai/messages"),
        (Vendor::Gpt, "/v1beta/openai/chat/completions"),
        (Vendor::Gemini, "/v1beta/openai/chat/completions"),
        (Vendor::Grok, "/v1beta/openai/chat/completions"),
        (Vendor::DeepSeek, "/v1beta/openai/chat/completions"),
        (Vendor::Qwen, "/v1beta/openai/chat/completions"),
    ] {
        let is_claude = vendor == Vendor::Claude;
        let (base, seen) = fake_endpoint(vec![(200, if is_claude { claude.clone() } else { gemini_reply("{}") })]).await;
        let done = vendor_gateway(vendor, &base).send(&mut ShieldSession::new(), Task::Grade, GRADE_PROMPT).await.unwrap();
        assert_eq!(done.text, "{}", "{vendor:?}");
        let seen = seen.lock().unwrap()[0].clone();
        assert_eq!(seen.path, path, "{vendor:?}");
        assert_eq!(seen.authorization, if is_claude { "" } else { "Bearer khoa-thu" }, "{vendor:?}");
        assert_eq!(seen.head.contains("x-api-key: khoa-thu") && seen.head.contains("anthropic-version: 2023-06-01"), is_claude, "{vendor:?}");
        let body = seen.body.to_string();
        assert!(body.contains("[SDT_1]") && !body.contains("0912345678"), "{vendor:?}: chỉ chỗ giữ rời hệ thống");
    }
}

#[tokio::test]
async fn mo_hinh_khong_nhan_muc_suy_nghi_thi_gui_lai_mot_lan() {
    let (base, seen) = fake_endpoint(vec![(400, json!({})), (200, gemini_reply("- Ý chính"))]).await;
    vendor_gateway(Vendor::Gpt, &base).send(&mut ShieldSession::new(), Task::Summarize, "Một đoạn.").await.unwrap();
    let seen = seen.lock().unwrap().clone();
    assert!(seen[0].body.get("reasoning_effort").is_some() && seen[1].body.get("reasoning_effort").is_none());
    assert_eq!(seen[0].body["messages"], seen[1].body["messages"]);
}
