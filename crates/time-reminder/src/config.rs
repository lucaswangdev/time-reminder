//! 配置读写：`~/Library/Application Support/time-reminder/config.json`。
//!
//! - 写入是原子的（先写临时文件再 rename）；
//! - 读到损坏的文件时，先备份成 `config.json.bak`，再使用默认值。

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use reminder_domain::Settings;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub interval_min: u32,
    pub snooze_min: u32,
    pub idle_threshold_min: u32,
    pub dark_mode: bool,
}

impl Default for Config {
    fn default() -> Self {
        let s = Settings::default();
        Self {
            interval_min: s.interval_min,
            snooze_min: s.snooze_min,
            idle_threshold_min: s.idle_threshold_min,
            dark_mode: false,
        }
    }
}

impl Config {
    pub fn from_settings(s: Settings, dark_mode: bool) -> Self {
        Self {
            interval_min: s.interval_min,
            snooze_min: s.snooze_min,
            idle_threshold_min: s.idle_threshold_min,
            dark_mode,
        }
    }
}

impl From<Config> for Settings {
    fn from(c: Config) -> Self {
        Settings {
            interval_min: c.interval_min,
            snooze_min: c.snooze_min,
            idle_threshold_min: c.idle_threshold_min,
        }
        .clamped()
    }
}

/// 配置文件路径。可用环境变量 `TIME_REMINDER_CONFIG` 覆盖（方便调试）。
pub fn config_path() -> PathBuf {
    if let Some(p) = std::env::var_os("TIME_REMINDER_CONFIG") {
        return PathBuf::from(p);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| ".".into());
    home.join("Library/Application Support/time-reminder/config.json")
}

pub fn load(path: &Path) -> Config {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Config::default(),
        Err(e) => {
            tracing::warn!("读取配置失败 {}: {e}，使用默认值", path.display());
            return Config::default();
        }
    };
    match serde_json::from_str::<Config>(&raw) {
        Ok(cfg) => Config::from_settings(Settings::from(cfg), cfg.dark_mode),
        Err(e) => {
            let bak = path.with_extension("json.bak");
            tracing::warn!("配置文件损坏：{e}，已备份到 {}", bak.display());
            let _ = fs::rename(path, &bak);
            Config::default()
        }
    }
}

pub fn save(path: &Path, cfg: &Config) -> io::Result<()> {
    let json = serde_json::to_string_pretty(cfg).map_err(io::Error::other)?;
    write_atomic(path, json.as_bytes())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "time-reminder-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn missing_file_gives_default() {
        assert_eq!(load(&temp_path("missing")), Config::default());
    }

    #[test]
    fn save_then_load_roundtrip() {
        let p = temp_path("roundtrip");
        let cfg = Config {
            interval_min: 20,
            snooze_min: 3,
            idle_threshold_min: 7,
            dark_mode: true,
        };
        save(&p, &cfg).unwrap();
        assert_eq!(load(&p), cfg);
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        let p = temp_path("corrupt");
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "{not json").unwrap();
        assert_eq!(load(&p), Config::default());
        assert!(p.with_extension("json.bak").exists());
        assert!(!p.exists());
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let p = temp_path("clamp");
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, r#"{"interval_min": 999}"#).unwrap();
        let cfg = load(&p);
        assert_eq!(cfg.interval_min, 60);
        assert_eq!(cfg.snooze_min, 5);
        assert!(!cfg.dark_mode);
    }
}
