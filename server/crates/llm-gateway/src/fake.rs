//! Nhà cung cấp mô hình giả, tiền định, dùng cho kiểm thử và cho chạy thử ở máy cá nhân.
//!
//! Nó không hiểu ngôn ngữ; nó chỉ làm đúng những gì luồng xem trước / chấp nhận / hoàn
//! tác cần kiểm được: trả về kết quả ổn định theo từng việc, giữ nguyên cấu trúc khối khi
//! dịch, và **không bao giờ chạm vào chỗ giữ định danh** để bước khôi phục ở gateway còn
//! việc mà làm.

use async_trait::async_trait;

use crate::provider::{ModelProvider, ProviderError};
use crate::sealed::{ModelReply, SealedPrompt, Task};

/// Nhà cung cấp giả tiền định: cùng đầu vào luôn cho cùng đầu ra.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeterministicFakeProvider;

#[async_trait]
impl ModelProvider for DeterministicFakeProvider {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        Ok(ModelReply::new(answer(prompt.masked_text(), prompt.task())))
    }
}

/// Câu trả lời tiền định cho một lời nhắc đã che.
fn answer(masked: &str, task: &Task) -> String {
    let lines: Vec<&str> = masked.lines().collect();
    match task {
        Task::Summarize => {
            let points: Vec<String> = lines
                .iter()
                .map(|line| first_clause(strip_marker(line).1).to_string())
                .filter(|point| !point.is_empty())
                .collect();
            format!("Tóm tắt {} đoạn: {}", points.len(), points.join(" "))
        }
        Task::Translate { target_language } => lines
            .iter()
            .map(|line| {
                let (marker, body) = strip_marker(line);
                format!("{marker}{target_language}: {body}")
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Task::Answer => answer_from_sources(masked),
        Task::Grade => grade_items(&lines),
        Task::DraftQuestions => draft_questions(&lines),
        Task::DraftExam => draft_exam(&lines),
        Task::Hint => hint(&lines),
        Task::Write => {
            let seed = lines
                .last()
                .map(|line| first_clause(strip_marker(line).1))
                .unwrap_or_default();
            format!("Viết tiếp: {seed}")
        }
    }
}

/// Giả lập gợi ý bậc 2: một câu hỏi cố định, nhắc tới dòng đầu (câu hỏi) để test thấy nó dùng lời
/// nhắc. Nếu lời nhắc có dòng `GIẢ_LỘ: <cụm>` thì chèn cụm đó vào câu, để test bộ lọc lộ ý.
fn hint(lines: &[&str]) -> String {
    if let Some(leak) = lines.iter().find_map(|l| l.strip_prefix("GIẢ_LỘ: ")) {
        return format!("Em có thấy {leak} trong văn bản không?");
    }
    "Em thử đọc lại đoạn có căn cứ: tác giả muốn nhấn mạnh điều gì ở đó?".to_string()
}

/// Giả lập chấm theo từng ý: không hiểu ngôn ngữ, chỉ trả JSON đúng khuôn của `Task::Grade`.
///
/// Lời nhắc chấm có dạng `CÂU HỎI: …`, `RUBRIC …` với các dòng `1. …`, `2. …`, `TRẢ LỜI CỦA HỌC
/// SINH:` rồi bài làm, cuối cùng `VĂN BẢN:`. Kết quả có đúng số ý như rubric: ý 1 đạt với trích
/// dẫn là hai âm tiết đầu của bài làm, các ý sau không đạt.
fn grade_items(lines: &[&str]) -> String {
    let section = |start: &str, stop: &str| -> Vec<&str> {
        lines
            .iter()
            .skip_while(|line| !line.starts_with(start))
            .skip(1)
            .take_while(|line| !line.starts_with(stop))
            .copied()
            .collect()
    };
    let points = section("RUBRIC", "TRẢ LỜI")
        .iter()
        .filter(|line| ordered_marker(line).is_some())
        .count();
    let answer = section("TRẢ LỜI", "VĂN BẢN:").join(" ");
    let quote: Vec<&str> = answer
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '[' | ']' | '_')))
        .filter(|word| !word.is_empty())
        .take(2)
        .collect();
    let items: Vec<serde_json::Value> = (0..points)
        .map(|n| match n {
            0 if !quote.is_empty() => serde_json::json!({"dat": true, "trich": quote.join(" ")}),
            _ => serde_json::json!({"dat": false, "trich": ""}),
        })
        .collect();
    serde_json::json!({
        "y": items,
        "nhan_xet": "Em đã trả lời đúng hướng.",
        "goi_y": "Em đọc lại câu căn cứ và thử nêu thêm một ý.",
    })
    .to_string()
}

/// Giả lập soạn đề theo khung (`draft-content --exam`): mỗi dòng `câu <số> | <mức> | … | <mã dạng> (…`
/// của khung thành một câu tự luận đúng khuôn. Dòng `GIẢ_THIẾU_CÂU: <số>` trong văn bản làm câu đó bị
/// bỏ, để test đường thử lại và báo thiếu.
fn draft_exam(lines: &[&str]) -> String {
    let skip = lines.iter().find_map(|l| l.split_once("GIẢ_THIẾU_CÂU: ")).map(|(_, n)| n.trim().to_string());
    let cau: Vec<serde_json::Value> = lines
        .iter()
        .filter_map(|line| {
            let cells: Vec<&str> = line.strip_prefix("câu ")?.split(" | ").collect();
            let [so, muc, _, dang] = cells[..] else { return None };
            if skip.as_deref() == Some(so) {
                return None;
            }
            let prompt = match muc {
                "nhận biết" => "Xác định đặc điểm nổi bật của văn bản.",
                "thông hiểu" => "Hình ảnh ở khổ đầu gợi cho em hiểu điều gì?",
                _ => "Từ văn bản, em rút ra điều gì cho bản thân? (Viết khoảng 5–7 dòng.)",
            };
            Some(serde_json::json!({
                "so": so.parse::<i64>().ok()?, "dang": dang.split(' ').next()?, "prompt": prompt, "evidence": [0],
                "rubric": [{ "y": "Nêu đúng ý chính", "tu_khoa": ["đáp án giả lập"], "goi_y": "Em đọc lại câu căn cứ xem sao?", "trong_so": 1 }],
                "explanation": "Câu do nhà cung cấp giả soạn để chạy thử.",
            }))
        })
        .collect();
    serde_json::json!({ "cau": cau }).to_string()
}

/// Giả lập soạn đề (ReadClue `draft-content`): không hiểu văn bản, chỉ dựng đúng khuôn 5 câu của
/// đề vào 10 từ các dòng `[i] câu` (2 nhận biết trắc nghiệm, 1 thông hiểu trắc nghiệm, 1 thông
/// hiểu trả lời ngắn, 1 vận dụng 5–7 dòng), kèm giải thích từng phương án và rubric có trọng số,
/// để kiểm luồng phân tích, kiểm cấu trúc và ghi tệp. Phương án đúng chép chữ của câu căn cứ,
/// nên chỗ giữ định danh đi nguyên vẹn tới bước khôi phục.
fn draft_questions(lines: &[&str]) -> String {
    let sentences: Vec<&str> = lines
        .iter()
        .filter_map(|line| {
            let (number, text) = line.trim().strip_prefix('[')?.split_once(']')?;
            number.parse::<usize>().ok()?;
            Some(text.trim())
        })
        .collect();
    if sentences.is_empty() {
        return r#"{"cau": []}"#.to_string();
    }
    let n = sentences.len();
    let clause = |i: usize, max: usize| -> String {
        let words: Vec<&str> = sentences[i % n].split_whitespace().take(max).collect();
        words.join(" ").trim_end_matches(['.', ',', ';', ':', '!', '?', '…']).to_string()
    };
    let mcq = |skill: &str, prompt: &str, i: usize, answer: usize| {
        let mut choices: Vec<String> = (1..=3)
            .map(|k| format!("Một chi tiết không có trong văn bản (phương án nhiễu {k})"))
            .collect();
        choices.insert(answer, clause(i, 10));
        let explanations: Vec<serde_json::Value> = (0..4)
            .map(|k| {
                if k == answer {
                    serde_json::Value::Null
                } else {
                    serde_json::json!("Văn bản không nhắc tới chi tiết này.")
                }
            })
            .collect();
        serde_json::json!({
            "kind": "mcq", "skill": skill, "prompt": prompt, "choices": choices,
            "answer_index": answer, "choice_explanations": explanations,
            "evidence": [i % n], "explanation": "Chi tiết này nằm ngay trong câu căn cứ của văn bản.",
        })
    };
    // Gợi ý không được chứa từ khoá: đổi sang câu khác nếu lỡ trùng.
    let point = |i: usize| {
        let keyword = clause(i, 2);
        let hint = ["Câu căn cứ nói điều gì? Em hãy diễn đạt bằng lời của mình.", "Em hãy đọc lại đoạn có căn cứ và nêu ý chính."]
            .into_iter()
            .find(|h| !contains_words(&words(h), &words(&keyword)))
            .unwrap_or("Em hãy nêu ý chính.");
        serde_json::json!({ "y": format!("Nêu được ý: {}", clause(i, 8)), "tu_khoa": [keyword], "goi_y": hint, "trong_so": 1 })
    };
    serde_json::json!({ "cau": [
        mcq("nhan_biet", "Chi tiết nào sau đây xuất hiện trong văn bản?", 0, 0),
        mcq("nhan_biet", "Theo văn bản, điều nào sau đây được nhắc tới?", 1, 1),
        mcq("thong_hieu", "Ý nào sau đây diễn đạt đúng nội dung của văn bản?", 2, 2),
        {
            "kind": "short", "skill": "thong_hieu", "prompt": "Nêu hai ý chính của văn bản.",
            "rubric": [point(3), point(4)], "evidence": [3 % n, 4 % n],
        },
        {
            "kind": "short", "skill": "van_dung",
            "prompt": "Từ nội dung văn bản, em rút ra điều gì cho bản thân? Viết đoạn văn 5–7 dòng.",
            "rubric": [
                { "y": "Nêu điều rút ra gắn với văn bản", "tu_khoa": ["bài học", "em học được", "cần"], "goi_y": "Điều gì trong văn bản khiến em suy nghĩ nhiều nhất?", "trong_so": 2 },
                { "y": "Lí giải bằng chi tiết trong văn bản", "tu_khoa": ["vì", "bởi", "chi tiết"], "goi_y": "Em dựa vào câu nào trong văn bản để nói như vậy?", "trong_so": 1 },
            ],
            "evidence": [n - 1],
        },
    ]})
    .to_string()
}

/// `hay` có chứa liền dãy `needle` không.
fn contains_words(hay: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Tách phần đánh dấu khối ở đầu dòng (tiêu đề, gạch đầu dòng, danh sách có số, trích
/// dẫn) khỏi phần nội dung, để bản dịch giữ nguyên cấu trúc khối.
fn strip_marker(line: &str) -> (&str, &str) {
    let trimmed_len = line.len() - line.trim_start().len();
    let (indent, rest) = line.split_at(trimmed_len);
    let marker_len = heading_marker(rest)
        .or_else(|| bullet_marker(rest))
        .or_else(|| ordered_marker(rest))
        .unwrap_or(0);
    (
        &line[..indent.len() + marker_len],
        rest[marker_len..].trim_start(),
    )
}

fn heading_marker(rest: &str) -> Option<usize> {
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    (hashes > 0 && rest.as_bytes().get(hashes) == Some(&b' ')).then_some(hashes + 1)
}

fn bullet_marker(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    (matches!(bytes.first(), Some(b'-' | b'*' | b'>')) && bytes.get(1) == Some(&b' ')).then_some(2)
}

fn ordered_marker(rest: &str) -> Option<usize> {
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let bytes = rest.as_bytes();
    (digits > 0 && bytes.get(digits) == Some(&b'.') && bytes.get(digits + 1) == Some(&b' '))
        .then_some(digits + 2)
}

/// Mệnh đề đầu tiên của một dòng: tới dấu chấm câu đầu tiên, hoặc cả dòng.
fn first_clause(body: &str) -> &str {
    match body.find(['.', ';', '!', '?']) {
        Some(end) => body[..end].trim_end(),
        None => body.trim_end(),
    }
}

/// Câu sẽ trả khi không nguồn nào nói tới câu hỏi. Máy chủ dựa vào việc có nguồn khớp hay
/// không (không phải vào câu chữ này) để đề nghị mở rộng phạm vi.
pub const NOT_FOUND: &str = "Không tìm thấy thông tin để trả lời trong phạm vi được phép.";

/// Trả lời giả lập: lấy tối đa ba dòng nguồn chứa nhiều từ của câu hỏi nhất, kèm số nguồn.
///
/// Văn bản vào có dạng `Câu hỏi: …`, một dòng trống, rồi từng nguồn mở đầu bằng `[n] Tiêu đề`.
/// So khớp không dấu nên câu hỏi gõ không dấu vẫn tìm được dòng có dấu.
fn answer_from_sources(masked: &str) -> String {
    let mut lines = masked.lines();
    let question = lines
        .next()
        .and_then(|line| line.strip_prefix("Câu hỏi:"))
        .unwrap_or_default();
    let asked = words(question);
    let wanted: Vec<String> = asked
        .iter()
        .filter(|word| word.chars().count() >= 2 && !STOP.contains(&word.as_str()))
        .cloned()
        .collect();
    // Cặp âm tiết liền nhau của câu hỏi: "nghi phep" chứ không phải "nghi" và "phep" rời.
    let pairs: Vec<(&str, &str)> = asked
        .windows(2)
        .map(|pair| (pair[0].as_str(), pair[1].as_str()))
        .collect();

    // Gom dòng theo nguồn trước, để khi khớp một tiêu đề thì lấy được các dòng thuộc mục đó.
    let mut rows: Vec<(usize, &str)> = Vec::new();
    // Tên từng nguồn: dòng trong trang "Quy trình nghỉ phép" là về nghỉ phép dù không nhắc lại
    // chữ đó — người đọc vẫn hiểu vậy, nên tên trang cũng được tính khi chấm điểm.
    let mut titles: Vec<Vec<String>> = vec![Vec::new()];
    let mut source = 0usize;
    for line in lines {
        let trimmed = line.trim();
        if let Some((number, title)) = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.split_once(']'))
            .and_then(|(n, title)| n.parse::<usize>().ok().map(|n| (n, title)))
        {
            source = number;
            titles.resize(number + 1, Vec::new());
            titles[number] = words(title);
            continue;
        }
        let body = strip_marker(trimmed).1.trim();
        if source == 0 || body.is_empty() || body.chars().all(|c| matches!(c, '|' | '-' | ' ')) {
            continue;
        }
        rows.push((source, trimmed));
    }

    let pair_count = |have: &[String]| {
        have.windows(2)
            .filter(|w| pairs.iter().any(|(a, b)| w[0] == *a && w[1] == *b))
            .count()
    };
    // (điểm, thứ tự, khớp ngay trong nội dung hay chỉ nhờ tên trang)
    let mut scored: Vec<(usize, usize, bool)> = Vec::new();
    for (order, (source, raw)) in rows.iter().enumerate() {
        let have = words(strip_marker(raw).1);
        let title = titles.get(*source).cloned().unwrap_or_default();
        let content_pairs = pair_count(&have);
        let title_pairs = pair_count(&title);
        let word_hits = wanted.iter().filter(|word| have.contains(word)).count();
        // Câu hỏi nhiều âm tiết thì dòng phải trùng ít nhất một cặp; một âm tiết trùng rời
        // (như "trình" trong "Lộ trình" và "Quy trình") không đủ để coi là liên quan.
        let in_content = if pairs.is_empty() {
            word_hits > 0
        } else {
            content_pairs > 0
        };
        if in_content || title_pairs > 0 {
            scored.push((
                content_pairs * 3 + title_pairs + word_hits,
                order,
                in_content,
            ));
        }
    }
    // Tên trang chỉ giúp khi nội dung không nhắc trực tiếp: có dòng khớp ngay trong nội dung
    // thì bỏ các dòng chỉ khớp nhờ tên trang, kẻo "Sổ tay nhân viên" kéo theo mọi dòng của nó.
    if scored.iter().any(|&(_, _, in_content)| in_content) {
        scored.retain(|&(_, _, in_content)| in_content);
    }
    if scored.is_empty() {
        return NOT_FOUND.to_string();
    }
    // Nhiều từ khớp trước; bằng nhau thì giữ thứ tự trong nguồn.
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let picked: Vec<String> = scored
        .iter()
        .take(3)
        .map(|&(_, order, _)| {
            let (source, raw) = rows[order];
            let body = strip_marker(raw).1.trim().trim_matches('|').trim();
            // Khớp vào một tiêu đề: câu trả lời là nội dung của mục đó, không phải cái tên mục.
            let section: Vec<&str> = if raw.starts_with('#') {
                rows[order + 1..]
                    .iter()
                    .take_while(|(s, line)| *s == source && !line.starts_with('#'))
                    .take(4)
                    .map(|(_, line)| strip_marker(line).1.trim())
                    .collect()
            } else {
                Vec::new()
            };
            if section.is_empty() {
                format!("- {body} [{source}]")
            } else {
                format!("- {body}: {} [{source}]", section.join("; "))
            }
        })
        .collect();
    format!(
        "Theo các trang trong phạm vi được phép:\n{}",
        picked.join("\n")
    )
}

/// Từ ngắn hay gặp, không mang nghĩa để so khớp.
const STOP: &[&str] = &[
    "la", "gi", "co", "khong", "the", "nao", "cua", "va", "cac", "nhung", "duoc", "cho", "toi",
    "minh", "ve", "trong", "mot", "nay", "do", "thi", "o", "bao", "nhieu", "sao", "ai",
];

/// Tách từ không dấu, chữ thường, bỏ dấu câu.
fn words(text: &str) -> Vec<String> {
    vn_text::fold_diacritics(text)
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_keeps_block_markers_and_line_count() {
        let masked = "# Tiêu đề\n- Mục một\n- Mục hai\n1. Bước đầu";
        let out = answer(
            masked,
            &Task::Translate {
                target_language: "en".to_string(),
            },
        );
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0], "# en: Tiêu đề");
        assert_eq!(lines[1], "- en: Mục một");
        assert_eq!(lines[2], "- en: Mục hai");
        assert_eq!(lines[3], "1. en: Bước đầu");
    }

    #[test]
    fn summary_covers_exactly_the_selected_lines() {
        let out = answer("Đoạn một. Thêm.\nĐoạn hai. Thêm.", &Task::Summarize);
        assert_eq!(out, "Tóm tắt 2 đoạn: Đoạn một Đoạn hai");
    }

    #[test]
    fn grade_returns_one_verdict_per_rubric_point() {
        let prompt = "CÂU HỎI: Hình ảnh nói lên điều gì?\n\nRUBRIC (các ý cần có, theo thứ tự):\n1. Ý một\n2. Ý hai\n3. Ý ba\n\nTRẢ LỜI CỦA HỌC SINH:\n\"Người phụ, nữ rất thủy chung.\n\nVĂN BẢN:\n1. Dòng thơ có số";
        let out: serde_json::Value = serde_json::from_str(&answer(prompt, &Task::Grade)).unwrap();
        let items = out["y"].as_array().unwrap();
        assert_eq!(items.len(), 3, "đúng số ý của rubric, không đếm dòng trong văn bản");
        assert_eq!(items[0]["dat"], true);
        assert_eq!(items[0]["trich"], "Người phụ");
        assert_eq!(items[1]["dat"], false);
        assert_eq!(items[2]["trich"], "");
        assert!(out.get("diem").is_none(), "khuôn mới không có điểm tự cho");
    }

    #[test]
    fn draft_questions_follow_the_exam_shape_and_keep_placeholders() {
        let masked = "Thể loại: truyện. Lớp: 7.\n[0] Bạn [HO_TEN_1] sống ở làng chài.\n[1] Mỗi sáng bạn ra biển.\n[2] Biển hôm nay lặng sóng.";
        let out: serde_json::Value = serde_json::from_str(&answer(masked, &Task::DraftQuestions)).unwrap();
        let cau = out["cau"].as_array().unwrap();
        let shape: Vec<(&str, &str)> = cau.iter().map(|q| (q["skill"].as_str().unwrap(), q["kind"].as_str().unwrap())).collect();
        assert_eq!(shape, [("nhan_biet", "mcq"), ("nhan_biet", "mcq"), ("thong_hieu", "mcq"), ("thong_hieu", "short"), ("van_dung", "short")]);
        assert!(cau[0]["choices"][0].as_str().unwrap().contains("[HO_TEN_1]"));
        assert!(cau[0]["choice_explanations"][0].is_null());
        assert!(cau.iter().all(|q| q["evidence"].as_array().unwrap().iter().all(|i| i.as_u64().unwrap() < 3)));
        assert!(cau[4]["prompt"].as_str().unwrap().contains("5–7 dòng"));
        assert_eq!(answer(masked, &Task::DraftQuestions), answer(masked, &Task::DraftQuestions));
        assert_eq!(answer("không có câu đánh số", &Task::DraftQuestions), r#"{"cau": []}"#);
    }

    #[test]
    fn placeholders_pass_through_untouched() {
        let out = answer("Liên hệ [TEN_1] qua [SDT_1].", &Task::Summarize);
        assert!(out.contains("[TEN_1]"));
        assert!(out.contains("[SDT_1]"));
    }
}
