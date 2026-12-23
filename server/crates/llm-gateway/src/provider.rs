use async_trait::async_trait;
use std::fmt;

use crate::sealed::{ModelReply, SealedPrompt};

/// Lỗi của nhà cung cấp mô hình.
#[derive(Debug)]
pub enum ProviderError {
    /// Chưa cấu hình nhà cung cấp thật.
    NotConfigured,
    /// Mô hình từ chối hoặc lỗi khi sinh câu trả lời.
    Failed(String),
    /// Dịch vụ mô hình tạm quá tải hoặc hết hạn mức (HTTP 429, 503): lỗi tạm, thử lại sau được.
    /// Tách khỏi [`ProviderError::Failed`] để nơi gọi báo "mô hình đang bận" thay vì "mô hình lỗi".
    Overloaded { status: u16 },
}

impl ProviderError {
    /// Lỗi tạm (quá tải, hết hạn mức theo phút) chứ không phải mô hình hỏng hay sai cấu hình.
    pub fn is_temporary(&self) -> bool {
        matches!(self, Self::Overloaded { .. })
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => write!(f, "chưa cấu hình nhà cung cấp mô hình ngôn ngữ"),
            Self::Failed(reason) => write!(f, "mô hình ngôn ngữ không trả lời được: {reason}"),
            Self::Overloaded { status } => {
                write!(f, "mô hình ngôn ngữ đang quá tải hoặc hết hạn mức (mã {status}), thử lại sau")
            }
        }
    }
}

impl std::error::Error for ProviderError {}

/// Ranh giới tới một mô hình ngôn ngữ.
///
/// Tham số là [`SealedPrompt`] — kiểu chỉ gateway dựng được — nên một bản cài đặt của
/// giao diện này **không thể bị gọi** từ nơi khác trong chương trình.
#[async_trait]
pub trait ModelProvider: Send + Sync {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError>;
}

/// Chỗ cắm duy nhất cho nhà cung cấp mô hình thật. Đợt MVP chưa chọn mô hình nào, nên chỗ
/// này để trống có chủ ý: điểm của đợt này là gateway và luồng xem trước, không phải chất
/// lượng mô hình.
pub struct RealModelProvider;

#[async_trait]
impl ModelProvider for RealModelProvider {
    async fn complete(&self, _prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        unimplemented!("chưa cắm nhà cung cấp mô hình ngôn ngữ thật cho đợt MVP")
    }
}
