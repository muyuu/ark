use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use serde_json::Value;

use crate::excerpt::excerpt;
use crate::log::Log;
use crate::{git, mise};

const DEFAULT: &str = "verify";

/// `flow commit` は確認なしで実行されるので、公開やデプロイのタスクを動かせないように名前で絞る。
const ALLOWED: [&str; 6] = ["verify", "test", "lint", "fmt", "check", "build"];

/// コミット前に流す検証。1 つが複数のコマンドからなることがある。
pub struct Check {
    name: String,
    commands: Vec<Command>,
}

/// 流す検証を決める。名前の指定が無ければ既定の検証を探し、それも無ければ空を返す。
/// 指定された検証が見つからないときはエラーにする。
pub fn resolve(dir: &Path, names: &[String]) -> Result<Vec<Check>> {
    if names.is_empty() {
        return Ok(find(dir, DEFAULT)?.into_iter().collect());
    }
    names
        .iter()
        .map(|name| {
            if !name.split(':').any(|part| ALLOWED.contains(&part)) {
                bail!(
                    "{name} は検証のタスクではない（名前に {} のどれかが要る）",
                    ALLOWED.join(" / ")
                );
            }
            find(dir, name)?.with_context(|| format!("検証 {name} が見つからない"))
        })
        .collect()
}

/// 順に流し、`検証 <名前> ok <秒>s` を返す。落ちたらそこで止め、原因の箇所をエラーにする。
pub fn run(checks: Vec<Check>, log: &Log) -> Result<String> {
    if checks.is_empty() {
        return Ok("検証なし".to_string());
    }

    let start = Instant::now();
    let mut names = Vec::new();
    for check in checks {
        for mut command in check.commands {
            if !log.run(command.env("NO_COLOR", "1"))? {
                bail!(
                    "検証 {} が失敗（コミットしていない）\n{}全文: {}",
                    check.name,
                    excerpt(&log.last_output()),
                    log.path().display()
                );
            }
        }
        names.push(check.name);
    }
    Ok(format!(
        "検証 {} ok {}s",
        names.join(", "),
        start.elapsed().as_secs()
    ))
}

fn find(dir: &Path, name: &str) -> Result<Option<Check>> {
    let commands = if name == DEFAULT {
        commands_from_file(dir)?
    } else {
        None
    };
    let commands = match commands {
        Some(commands) => commands,
        None if has_mise_task(dir, name)? => {
            let mut c = mise::command(dir);
            c.args(["run", name]);
            vec![c]
        }
        None => return Ok(None),
    };
    Ok(Some(Check {
        name: name.to_string(),
        commands,
    }))
}

/// `~/.config/flow/<repo>.verify`（1 行 1 コマンド。空行と # は無視）
fn commands_from_file(dir: &Path) -> Result<Option<Vec<Command>>> {
    let home = std::env::var("HOME").context("HOME が無い")?;
    let path = PathBuf::from(home)
        .join(".config/flow")
        .join(format!("{}.verify", git::repo_name(dir)?));
    if !path.exists() {
        return Ok(None);
    }

    let text =
        std::fs::read_to_string(&path).with_context(|| format!("{} を読めない", path.display()))?;
    let commands = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let mut c = mise::wrap(dir, "sh");
            c.args(["-c", line]);
            c
        })
        .collect();
    Ok(Some(commands))
}

fn has_mise_task(dir: &Path, name: &str) -> Result<bool> {
    if !mise::is_installed() {
        return Ok(false);
    }
    let out = mise::command(dir)
        .args(["tasks", "ls", "--json"])
        .output()?;
    if !out.status.success() {
        bail!(
            "mise のタスクを読めない（コミットしていない）: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let tasks: Vec<Value> =
        serde_json::from_slice(&out.stdout).context("mise のタスク一覧を解釈できない")?;
    Ok(tasks.iter().any(|t| t["name"] == name))
}
