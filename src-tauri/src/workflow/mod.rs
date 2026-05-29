use serde::{Deserialize, Serialize};

use crate::project;

pub const PHASE_ORDER: &[&str] = &[
    "settings_chat",
    "title_pitch",
    "outline",
    "drafting",
    "review",
    "done",
];

/// 统一当前流水线阶段
pub fn normalize_phase(phase: &str) -> &str {
    match phase {
        "settings_chat" | "title_pitch" | "outline" | "drafting" | "review" | "done" => phase,
        _ => "settings_chat",
    }
}

pub fn set_phase_checked(slug: &str, phase: &str) -> anyhow::Result<crate::project::NovelMeta> {
    if !PHASE_ORDER.contains(&phase) {
        anyhow::bail!("无效阶段: {}", phase);
    }
    crate::project::set_phase(slug, phase)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleInfo {
    pub id: String,
    pub label: String,
    pub profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseStep {
    pub id: String,
    pub label: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhasePlan {
    pub phase: String,
    pub label: String,
    pub hint: String,
    pub suggested_roles: Vec<String>,
    pub steps: Vec<PhaseStep>,
    pub next_phase: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRoleStepResult {
    pub content: String,
    pub model: String,
    pub role_skill: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase_suggestion: Option<String>,
}

/// 根据项目状态建议用户下一步（非强制）
pub fn suggest_next_action(slug: &str) -> Option<String> {
    let meta = project::get_meta(slug).ok()?;
    let phase = normalize_phase(&meta.phase);
    match phase {
        "settings_chat" => {
            Some("设定聊够 10 轮后点「结束对话」；可随时回大堂，下次从书架继续。".to_string())
        }
        "title_pitch" => Some("书名与简介定稿后，可进入大纲阶段。".to_string()),
        "outline" => {
            let acts = project::read_text_file(slug, "outline/acts.md").unwrap_or_default();
            if acts.len() < 80 {
                Some("大纲还较短，建议继续与引路人打磨后点击「确定大纲」。".to_string())
            } else {
                Some("大纲已较完整，满意后可点击「确定大纲」。".to_string())
            }
        }
        "drafting" => {
            let chs = project::list_chapters(slug).ok()?;
            let pending = chs
                .iter()
                .filter(|c| c.status == "planned" || c.status == "drafting")
                .count();
            if pending > 0 {
                Some(format!("尚有 {pending} 章待写，可使用「自动连载」或逐章起草。"))
            } else {
                Some("各章已起草，可进入审校阶段。".to_string())
            }
        }
        "review" => Some("审校完成后可导出全书或标记完成。".to_string()),
        _ => None,
    }
}

pub fn list_roles() -> Vec<RoleInfo> {
    vec![
        RoleInfo {
            id: "novel-architect".into(),
            label: "架构师 · 章表".into(),
            profile: "planner".into(),
        },
        RoleInfo {
            id: "novel-worldbuilder".into(),
            label: "世界观".into(),
            profile: "planner".into(),
        },
        RoleInfo {
            id: "novel-cast".into(),
            label: "人物".into(),
            profile: "planner".into(),
        },
        RoleInfo {
            id: "novel-scene-planner".into(),
            label: "场景规划".into(),
            profile: "planner".into(),
        },
        RoleInfo {
            id: "novel-writer".into(),
            label: "写手 · 正文".into(),
            profile: "writer".into(),
        },
        RoleInfo {
            id: "novel-continuity".into(),
            label: "一致性审校".into(),
            profile: "reviewer".into(),
        },
        RoleInfo {
            id: "novel-editor".into(),
            label: "编辑 · 润色".into(),
            profile: "writer".into(),
        },
    ]
}

pub fn phase_plan(phase: &str) -> PhasePlan {
    let phase = normalize_phase(phase);

    let (label, hint, suggested_roles) = match phase {
        "settings_chat" => (
            "设定聊天",
            "与引路人聊世界观与人物；满 10 轮后可结束，随时可离开，对话会自动保存。",
            vec!["novel-intake"],
        ),
        "title_pitch" => (
            "书名与简介",
            "与引路人确认书名、简介；可点选候选或继续聊、自定义。",
            vec!["novel-intake"],
        ),
        "outline" => (
            "大纲",
            "生成全书大纲与初步章表，可多轮修改，满意后点击「开始写作」。",
            vec!["novel-architect"],
        ),
        "drafting" => (
            "正文写作",
            "左侧章节稿本，右侧任务日志；可随时留言或打断创作。",
            vec!["novel-writer"],
        ),
        "review" => (
            "审校",
            "一致性检查与润色，定稿 final.md。",
            vec!["novel-continuity", "novel-editor"],
        ),
        "done" => (
            "完成",
            "可导出全书 exports/full.md。",
            vec![],
        ),
        _ => ("未知", "", vec![]),
    };

    let steps: Vec<PhaseStep> = PHASE_ORDER
        .iter()
        .map(|id| PhaseStep {
            id: id.to_string(),
            label: phase_label(id).to_string(),
            hint: String::new(),
        })
        .collect();

    let next_phase = next_phase_id(phase).map(|s| s.to_string());

    PhasePlan {
        phase: phase.to_string(), // already normalized
        label: label.to_string(),
        hint: hint.to_string(),
        suggested_roles: suggested_roles.into_iter().map(String::from).collect(),
        steps,
        next_phase,
    }
}

fn phase_label(id: &str) -> &str {
    match normalize_phase(id) {
        "settings_chat" => "设定",
        "title_pitch" => "书名简介",
        "outline" => "大纲",
        "drafting" => "写作",
        "review" => "审校",
        "done" => "完成",
        _ => "—",
    }
}

pub fn next_phase_id(current: &str) -> Option<&'static str> {
    let current = normalize_phase(current);
    let pos = PHASE_ORDER.iter().position(|&p| p == current)?;
    PHASE_ORDER.get(pos + 1).copied()
}

