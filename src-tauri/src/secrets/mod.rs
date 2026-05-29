use anyhow::Context;

/// 从系统密钥链读取 API Key（Windows Credential Manager）
pub fn get_api_key(ref_name: &str) -> anyhow::Result<Option<String>> {
    let entry = keyring_entry(ref_name)?;
    match entry.get_password() {
        Ok(p) => Ok(Some(p)),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("No matching entry") || msg.contains("not found") {
                Ok(None)
            } else {
                Err(e.into())
            }
        }
    }
}

pub fn set_api_key(ref_name: &str, key: &str) -> anyhow::Result<()> {
    let entry = keyring_entry(ref_name)?;
    entry
        .set_password(key)
        .context("failed to store API key in keyring")
}

pub fn delete_api_key(ref_name: &str) -> anyhow::Result<()> {
    let entry = keyring_entry(ref_name)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("No matching entry") || msg.contains("not found") {
                Ok(())
            } else {
                Err(e.into())
            }
        }
    }
}

fn keyring_entry(ref_name: &str) -> anyhow::Result<keyring::Entry> {
    keyring::Entry::new("ai-writer-agent", ref_name).context("keyring entry")
}

// keyring 3.x API - need to check if Entry::new works
