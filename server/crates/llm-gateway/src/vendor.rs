//! Khác biệt giữa các dịch vụ mô hình: địa chỉ, thân yêu cầu và cách đọc phản hồi. Tệp này chỉ dựng
//! và đọc JSON, không gọi mạng và không niêm phong lời nhắc; nơi duy nhất gửi đi là `local_model.rs`.
//!
//! Tham số theo tài liệu chính thức của từng hãng, đọc ngày 2026-12-30.

use serde_json::{json, Value};

use crate::provider::ProviderError;

/// Phần cộng thêm cho mô hình có bước suy nghĩ: chữ suy nghĩ tính chung vào trần chữ được sinh, nên
/// giữ nguyên trần của câu trả lời thì mô hình hết chỗ trước khi viết ra JSON.
const THINKING_ROOM: u32 = 4_000;

/// Nơi chạy mô hình.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vendor {
    /// Mô hình tự chạy (vLLM, llama.cpp, Ollama): `{địa chỉ}/v1/chat/completions`.
    Local,
    /// Anthropic, API Messages.
    Claude,
    /// OpenAI.
    Gpt,
    /// Google, cổng chuẩn OpenAI.
    Gemini,
    /// xAI.
    Grok,
    DeepSeek,
    /// Qwen Cloud (Alibaba), vùng Singapore. Khoá phải tạo ở đúng vùng này.
    Qwen,
    /// Dịch vụ chuẩn OpenAI khác, người vận hành tự đặt địa chỉ: `{địa chỉ}/chat/completions`.
    Other,
}

impl Vendor {
    /// Đọc tên hãng trong cấu hình (`READCLUE_LLM_PROVIDER`).
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.trim().to_lowercase().as_str() {
            "claude" | "anthropic" => Self::Claude,
            "gpt" | "openai" => Self::Gpt,
            "gemini" | "google" => Self::Gemini,
            "grok" | "xai" => Self::Grok,
            "deepseek" => Self::DeepSeek,
            "qwen" | "alibaba" => Self::Qwen,
            "khac" | "other" => Self::Other,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Claude => "claude",
            Self::Gpt => "gpt",
            Self::Gemini => "gemini",
            Self::Grok => "grok",
            Self::DeepSeek => "deepseek",
            Self::Qwen => "qwen",
            Self::Other => "khac",
        }
    }

    /// Địa chỉ cố định của hãng. `None`: người vận hành phải tự đặt địa chỉ.
    pub fn fixed_base(self) -> Option<&'static str> {
        match self {
            Self::Claude => Some("https://api.anthropic.com/v1"),
            Self::Gpt => Some("https://api.openai.com/v1"),
            Self::Gemini => Some("https://generativelanguage.googleapis.com/v1beta/openai"),
            Self::Grok => Some("https://api.x.ai/v1"),
            Self::DeepSeek => Some("https://api.deepseek.com"),
            Self::Qwen => Some("https://ap-southeast-1.maas.qwencloudapi.com/compatible-mode/v1"),
            Self::Local | Self::Other => None,
        }
    }

    /// Thân yêu cầu sinh chữ. `limit` là trần chữ của câu trả lời, chưa tính phần suy nghĩ.
    pub(crate) fn body(self, model: &str, system: &str, text: &str, limit: u32, json_mode: bool) -> Value {
        if self == Self::Claude {
            // Mô hình Claude mới từ chối `temperature`; chế độ JSON dựa vào lời dặn, bộ đọc tự tìm đối tượng.
            return json!({
                "model": model,
                "max_tokens": limit + THINKING_ROOM,
                "system": system,
                "messages": [{"role": "user", "content": text}],
                "output_config": {"effort": "low"},
            });
        }
        let mut body = json!({
            "model": model,
            "stream": false,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": text},
            ],
        });
        let extra = match self {
            // GPT đời mới từ chối `max_tokens` và `temperature`; Grok khuyên bỏ `max_tokens`.
            Self::Gpt | Self::Grok => json!({"max_completion_tokens": limit + THINKING_ROOM, "reasoning_effort": "low"}),
            Self::Gemini => json!({"max_tokens": limit + THINKING_ROOM, "reasoning_effort": "low", "temperature": 0.3}),
            // DeepSeek mặc định bật suy nghĩ; tắt để nhanh và để `temperature` có tác dụng.
            Self::DeepSeek => json!({"max_tokens": limit, "temperature": 0.3, "thinking": {"type": "disabled"}}),
            // Bộ thử 2026-12-30: Qwen4-35B bật suy nghĩ không chấm đúng hơn mà chậm hơn.
            Self::Qwen => json!({"max_tokens": limit, "temperature": 0.3, "enable_thinking": false}),
            // Qwen từ đời 3 tự bật suy nghĩ nếu không tắt trong khuôn hội thoại của vLLM hay llama.cpp.
            Self::Local if model.to_lowercase().contains("qwen") => {
                json!({"max_tokens": limit, "temperature": 0.3, "chat_template_kwargs": {"enable_thinking": false}})
            }
            _ => json!({"max_tokens": limit, "temperature": 0.3}),
        };
        if let (Some(body), Value::Object(extra)) = (body.as_object_mut(), extra) {
            body.extend(extra);
            if json_mode {
                body.insert("response_format".into(), json!({"type": "json_object"}));
            }
        }
        body
    }

    /// Văn bản trả lời trong phản hồi. Trường thừa (như `extra_content` của Gemini) bị bỏ qua.
    pub(crate) fn reply_text(self, body: &Value) -> Result<String, ProviderError> {
        let text = if self == Self::Claude {
            // Khối đầu có thể là phần suy nghĩ: chỉ ghép các khối chữ.
            body.pointer("/content")
                .and_then(Value::as_array)
                .map(|blocks| blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect::<String>())
        } else {
            body.pointer("/choices/0/message/content").and_then(Value::as_str).map(str::to_string)
        };
        text.map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .ok_or_else(|| ProviderError::Failed("phản hồi của mô hình không có nội dung".into()))
    }
}

/// Bỏ các trường tuỳ chọn mà máy chủ hay mô hình đời cũ có thể không nhận. Trả `false` khi không có gì
/// để bỏ, tức là gửi lại cũng vô ích.
pub(crate) fn drop_optional(body: &mut Value) -> bool {
    let Some(fields) = body.as_object_mut() else { return false };
    let before = fields.len();
    for name in ["response_format", "reasoning_effort", "output_config", "chat_template_kwargs"] {
        fields.remove(name);
    }
    fields.len() < before
}

#[cfg(test)]
mod tests {
    use super::*;

    const VENDORS: [Vendor; 7] = [Vendor::Claude, Vendor::Gpt, Vendor::Gemini, Vendor::Grok, Vendor::DeepSeek, Vendor::Qwen, Vendor::Other];

    #[test]
    fn doc_ten_hang() {
        for v in VENDORS {
            assert_eq!(Vendor::parse(v.name()), Some(v));
        }
        assert_eq!(Vendor::parse(" OpenAI "), Some(Vendor::Gpt));
        assert_eq!(Vendor::parse("anthropic"), Some(Vendor::Claude));
        assert_eq!(Vendor::parse("local"), None, "local là chế độ, không phải hãng");
        assert_eq!(Vendor::parse(""), None);
        assert!(VENDORS.iter().filter_map(|v| v.fixed_base()).all(|b| b.starts_with("https://") && !b.ends_with('/')));
    }

    #[test]
    fn than_yeu_cau_dung_tham_so_tung_hang() {
        let b = |v: Vendor| v.body("m", "dặn", "bài", 700, true);
        for v in [Vendor::Claude, Vendor::Gpt, Vendor::Grok] {
            assert!(b(v).get("temperature").is_none(), "{v:?}");
        }
        for v in [Vendor::Gpt, Vendor::Grok] {
            assert!(b(v).get("max_tokens").is_none(), "{v:?}");
            assert_eq!(b(v)["max_completion_tokens"], 4_700, "{v:?}");
        }
        assert_eq!(b(Vendor::Claude)["max_tokens"], 4_700);
        assert_eq!(b(Vendor::Claude)["system"], "dặn");
        assert_eq!(b(Vendor::Claude)["messages"], json!([{"role": "user", "content": "bài"}]));
        assert_eq!(b(Vendor::DeepSeek)["thinking"]["type"], "disabled");
        assert_eq!(b(Vendor::Qwen)["enable_thinking"], false);
        assert_eq!(b(Vendor::Other)["max_tokens"], 700);
        for v in [Vendor::Gpt, Vendor::Gemini, Vendor::Grok, Vendor::DeepSeek, Vendor::Qwen, Vendor::Other, Vendor::Local] {
            assert_eq!(b(v)["messages"][1]["content"], "bài", "{v:?}");
            assert_eq!(b(v)["response_format"]["type"], "json_object", "{v:?}");
        }
        assert!(b(Vendor::Local).get("chat_template_kwargs").is_none());
        for m in ["Qwen/Qwen3-8B-AWQ", "Qwen/Qwen3.5-9B", "qwen4-35b-a3b"] {
            assert_eq!(Vendor::Local.body(m, "", "", 700, true)["chat_template_kwargs"]["enable_thinking"], false, "{m}");
        }
    }

    #[test]
    fn doc_phan_hoi_claude_bo_khoi_suy_nghi() {
        let body = json!({"content": [{"type": "thinking", "thinking": "…"}, {"type": "text", "text": " {\"y\": []} "}], "stop_reason": "end_turn"});
        assert_eq!(Vendor::Claude.reply_text(&body).unwrap(), "{\"y\": []}");
        assert!(Vendor::Claude.reply_text(&json!({"content": [], "stop_reason": "refusal"})).is_err());
    }

    #[test]
    fn bo_truong_tuy_chon_chi_mot_lan() {
        let mut body = Vendor::Gpt.body("m", "", "", 700, true);
        assert!(drop_optional(&mut body));
        assert!(body.get("reasoning_effort").is_none() && body.get("response_format").is_none());
        assert_eq!(body["max_completion_tokens"], 4_700);
        assert!(!drop_optional(&mut body), "không còn gì để bỏ thì không gửi lại");
    }
}
