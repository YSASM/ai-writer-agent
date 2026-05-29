use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 全局 LLM 请求取消标志（新请求开始前 reset，打断时 cancel）
#[derive(Clone, Default)]
pub struct LlmCancelState {
    flag: Arc<AtomicBool>,
}

impl LlmCancelState {
    pub fn atomic(&self) -> &AtomicBool {
        self.flag.as_ref()
    }

    pub fn reset(&self) {
        self.flag.store(false, Ordering::SeqCst);
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    pub fn check(&self) -> anyhow::Result<()> {
        if self.is_cancelled() {
            anyhow::bail!("请求已取消");
        }
        Ok(())
    }
}
