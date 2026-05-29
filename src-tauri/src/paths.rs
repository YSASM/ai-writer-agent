use std::fs;
use std::path::{Path, PathBuf};

/// 仓库根目录（开发时：src-tauri 的上一级）
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn app_state_root() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| repo_root())
        .join("ai-writer-agent")
}

fn data_root_pointer_path() -> PathBuf {
    app_state_root().join("data-root.txt")
}

pub fn default_data_root() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(repo_root)
        .join(".awa")
}

fn read_data_root_override() -> Option<PathBuf> {
    let p = data_root_pointer_path();
    if !p.exists() {
        return None;
    }
    let raw = fs::read_to_string(p).ok()?;
    let s = raw.trim().trim_start_matches('\u{feff}');
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s))
    }
}

pub fn data_root() -> PathBuf {
    read_data_root_override().unwrap_or_else(default_data_root)
}

pub fn novels_root() -> PathBuf {
    data_root().join("novels")
}

pub fn skills_root() -> PathBuf {
    repo_root().join("skills")
}

pub fn presets_path() -> PathBuf {
    skills_root()
        .join("_shared")
        .join("models")
        .join("presets.yaml")
}

/// 用户配置目录（llm-config.yaml 等）
pub fn user_config_dir() -> PathBuf {
    data_root()
}

pub fn llm_config_path() -> PathBuf {
    user_config_dir().join("llm-config.yaml")
}

pub fn legacy_user_config_dir() -> PathBuf {
    app_state_root()
}

pub fn legacy_novels_root() -> PathBuf {
    repo_root().join("novels")
}

fn copy_dir_merge(src: &Path, dst: &Path) -> anyhow::Result<()> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_merge(&src_path, &dst_path)?;
        } else if !dst_path.exists() {
            if let Some(parent) = dst_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

fn write_data_root_override(path: Option<&Path>) -> anyhow::Result<()> {
    let ptr = data_root_pointer_path();
    if let Some(parent) = ptr.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = match path {
        Some(p) => p.to_string_lossy().to_string(),
        None => String::new(),
    };
    fs::write(ptr, text)?;
    Ok(())
}

pub fn migrate_data_root(target: &Path) -> anyhow::Result<()> {
    let target = target.to_path_buf();
    if target.starts_with(legacy_novels_root()) || target.starts_with(legacy_user_config_dir()) {
        anyhow::bail!("目标目录不能位于旧数据目录内部");
    }
    fs::create_dir_all(&target)?;

    let current = data_root();
    if current != target && current.exists() {
        copy_dir_merge(&current, &target)?;
    }

    let legacy_cfg = legacy_user_config_dir();
    if legacy_cfg.exists() {
        copy_dir_merge(&legacy_cfg, &target)?;
    }
    let legacy_novels = legacy_novels_root();
    if legacy_novels.exists() {
        copy_dir_merge(&legacy_novels, &target.join("novels"))?;
    }

    write_data_root_override(Some(&target))?;
    Ok(())
}

pub fn reset_data_root_to_default() -> anyhow::Result<()> {
    let target = default_data_root();
    migrate_data_root(&target)?;
    write_data_root_override(None)?;
    Ok(())
}
