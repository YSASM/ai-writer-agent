use super::types::ChatMessage;

/// 拆出 system 与对话消息（Anthropic / Gemini 需要）
pub fn split_system(messages: Vec<ChatMessage>) -> (Option<String>, Vec<ChatMessage>) {
    let mut system_parts = Vec::new();
    let mut rest = Vec::new();
    for m in messages {
        if m.role == "system" {
            system_parts.push(m.content);
        } else {
            rest.push(m);
        }
    }
    let system = if system_parts.is_empty() {
        None
    } else {
        Some(system_parts.join("\n\n"))
    };
    (system, rest)
}
