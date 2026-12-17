use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

pub fn command(dir: &Path) -> Command {
    let mut c = Command::new("git");
    c.current_dir(dir);
    c
}

/// メインチェックアウトのディレクトリ名。worktree の中でも同じ名前になる。
pub fn repo_name(dir: &Path) -> Result<String> {
    let common =
        capture(command(dir).args(["rev-parse", "--path-format=absolute", "--git-common-dir"]))?;
    let name = Path::new(common.trim())
        .parent()
        .and_then(Path::file_name)
        .context("リポジトリ名が分からない")?;
    Ok(name.to_string_lossy().into_owned())
}

/// 未ステージの変更を `<追加行数>\t<削除行数>\t<パス>` で返す。
pub fn unstaged(dir: &Path) -> Result<HashSet<String>> {
    let text = capture(command(dir).args(["-c", "core.quotepath=false", "diff", "--numstat"]))?;
    Ok(text.lines().map(str::to_string).collect())
}

pub fn is_tracked(dir: &Path, file: &str) -> bool {
    capture(command(dir).args(["ls-files", "--", file])).is_ok_and(|s| !s.is_empty())
}

/// `<短縮ハッシュ> <タイトル>（N ファイル +A -D）`
pub fn describe_head(dir: &Path) -> Result<String> {
    let text = capture(command(dir).args(["show", "--numstat", "--format=%h %s", "HEAD"]))?;
    let mut lines = text.lines();
    let title = lines.next().unwrap_or_default();

    let (mut files, mut added, mut deleted) = (0, 0, 0);
    for line in lines.filter(|l| !l.is_empty()) {
        // バイナリの行数は `-` になる。
        let mut counts = line.split('\t').map(|n| n.parse::<u32>().unwrap_or(0));
        files += 1;
        added += counts.next().unwrap_or(0);
        deleted += counts.next().unwrap_or(0);
    }
    Ok(format!("{title}（{files} ファイル +{added} -{deleted}）"))
}

fn capture(command: &mut Command) -> Result<String> {
    let out = command.output().context("git を起動できない")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
