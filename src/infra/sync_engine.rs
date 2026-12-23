use std::fs;
use std::path::Path;

use crate::domain::sync::{AgentRuntime, SkillSyncRecord, SyncReport, SyncStatus};
use crate::error::{KarakuriError, Result};

/// Synchronizes skill assets across multiple local AI agent runtimes.
pub struct SyncEngine;

impl SyncEngine {
    pub fn run() -> Result<SyncReport> {
        let home = dirs::home_dir().ok_or(KarakuriError::HomeNotFound)?;
        let runtimes = detect_agent_runtimes(&home);
        let master_skills_dir = home.join(".gemini/config/skills");

        let mut report = SyncReport {
            runtimes_detected: runtimes.len(),
            ..Default::default()
        };

        if !master_skills_dir.exists() {
            return Ok(report);
        }

        let available_skills = list_skills(&master_skills_dir)?;
        report.skills_synced = available_skills.len();

        for runtime in &runtimes {
            for skill in &available_skills {
                let status = sync_single_skill(&master_skills_dir, &runtime.skills_dir, skill)?;
                report.records.push(SkillSyncRecord {
                    runtime_name: runtime.name,
                    skill_name: skill.clone(),
                    status,
                });
            }
        }

        Ok(report)
    }
}

fn detect_agent_runtimes(home: &Path) -> Vec<AgentRuntime> {
    let mut list = Vec::new();
    let candidates = [
        (
            "Antigravity / Gemini",
            ".gemini/config",
            ".gemini/config/skills",
        ),
        ("Standard Agents / OpenCode", ".agents", ".agents/skills"),
        ("Claude Agent", ".claude", ".claude/skills"),
        ("Codex Agent", ".codex", ".codex/skills"),
    ];

    for (name, base, skills) in candidates {
        let base_dir = home.join(base);
        if base_dir.exists() {
            list.push(AgentRuntime::new(name, home.join(skills)));
        }
    }
    list
}

fn list_skills(dir: &Path) -> Result<Vec<String>> {
    let mut skills = Vec::new();
    let entries = fs::read_dir(dir).map_err(|source| KarakuriError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    for entry in entries.flatten() {
        if entry.path().is_dir() && entry.path().join("SKILL.md").exists() {
            skills.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    skills.sort();
    Ok(skills)
}

fn sync_single_skill(
    master_dir: &Path,
    target_skills_dir: &Path,
    skill_name: &str,
) -> Result<SyncStatus> {
    let src = master_dir.join(skill_name);
    let dst = target_skills_dir.join(skill_name);

    if !dst.exists() {
        copy_dir_recursive(&src, &dst)?;
        return Ok(SyncStatus::Created);
    }

    if !dirs_equal(&src, &dst)? {
        copy_dir_recursive(&src, &dst)?;
        return Ok(SyncStatus::Updated);
    }

    Ok(SyncStatus::UpToDate)
}

fn dirs_equal(src: &Path, dst: &Path) -> Result<bool> {
    let mut src_files = Vec::new();
    let mut dst_files = Vec::new();
    collect_files(src, src, &mut src_files)?;
    collect_files(dst, dst, &mut dst_files)?;
    src_files.sort();
    dst_files.sort();

    if src_files != dst_files {
        return Ok(false);
    }
    for rel in src_files {
        let a = fs::read(src.join(&rel)).map_err(|source| KarakuriError::Io {
            path: src.join(&rel),
            source,
        })?;
        let b = fs::read(dst.join(&rel)).map_err(|source| KarakuriError::Io {
            path: dst.join(&rel),
            source,
        })?;
        if a != b {
            return Ok(false);
        }
    }
    Ok(true)
}

fn collect_files(root: &Path, current: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<()> {
    let entries = fs::read_dir(current).map_err(|source| KarakuriError::Io {
        path: current.to_path_buf(),
        source,
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_path_buf());
        }
    }
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst).map_err(|source| KarakuriError::Io {
        path: dst.to_path_buf(),
        source,
    })?;

    let entries = fs::read_dir(src).map_err(|source| KarakuriError::Io {
        path: src.to_path_buf(),
        source,
    })?;

    for entry in entries.flatten() {
        let path = entry.path();
        let dest_child = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &dest_child)?;
        } else {
            fs::copy(&path, &dest_child).map_err(|source| KarakuriError::Io {
                path: dest_child,
                source,
            })?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_detects_sibling_file_changes() {
        let base = std::env::temp_dir().join(format!("kara-sync-{}", std::process::id()));
        let master = base.join("master");
        let target = base.join("target");
        let skill_src = master.join("demo");
        let skill_dst = target.join("demo");
        fs::create_dir_all(&skill_src).expect("create src");
        fs::create_dir_all(&skill_dst).expect("create dst");
        fs::write(skill_src.join("SKILL.md"), b"same").expect("write src skill");
        fs::write(skill_dst.join("SKILL.md"), b"same").expect("write dst skill");
        fs::write(skill_src.join("helper.txt"), b"v2").expect("write src helper");
        fs::write(skill_dst.join("helper.txt"), b"v1").expect("write dst helper");

        let status = sync_single_skill(&master, &target, "demo").expect("sync skill");
        assert!(matches!(status, SyncStatus::Updated));
        assert_eq!(
            fs::read(skill_dst.join("helper.txt")).expect("read synced helper"),
            b"v2"
        );

        let _ = fs::remove_dir_all(&base);
    }
}
