use std::path::Path;

use anyhow::{bail, Result};

use crate::excerpt::excerpt;
use crate::log::Log;
use crate::{git, mise, verify, CommitArgs};

/// 検証してコミットし、結果の 1 行を返す。検証が落ちたらコミットしない。
pub fn run(args: &CommitArgs) -> Result<String> {
    let checks = verify::resolve(&args.dir, &args.verify)?;
    let log = Log::create()?;

    let before = git::unstaged(&args.dir)?;
    let verified = verify::run(checks, &log)?;
    let after = git::unstaged(&args.dir)?;

    if !commit(args, &log)? {
        bail!(
            "git が失敗（コミットしていない）\n{}全文: {}",
            excerpt(&log.last_output()),
            log.path().display()
        );
    }
    log.discard();

    let mut summary = git::describe_head(&args.dir)? + &verified;
    let left = git::unstaged(&args.dir)?;
    let mut rewritten: Vec<&str> = after
        .difference(&before)
        .filter(|l| left.contains(*l))
        .filter_map(|l| l.splitn(3, '\t').nth(2))
        .collect();
    if !rewritten.is_empty() {
        rewritten.sort_unstable();
        summary += &format!("\n検証中に変わった（未コミット）: {}", rewritten.join(" "));
    }
    Ok(summary)
}

fn commit(args: &CommitArgs, log: &Log) -> Result<bool> {
    let addable = addable(&args.dir, &args.files);
    if !addable.is_empty() && !log.run(git::command(&args.dir).args(["add", "--"]).args(addable))? {
        return Ok(false);
    }

    let mut commit = mise::wrap(&args.dir, "git");
    commit.arg("commit");
    for m in &args.message {
        commit.args(["-m", m]);
    }
    // パスを渡すと、ほかにステージ済みのものを含めずにコミットする。
    log.run(commit.arg("--").args(&args.files))
}

/// 削除をステージ済みのファイルは、`git add` に渡すと「見つからない」で失敗するので除く。
fn addable<'a>(dir: &Path, files: &'a [String]) -> Vec<&'a String> {
    files
        .iter()
        .filter(|f| dir.join(f).symlink_metadata().is_ok() || git::is_tracked(dir, f))
        .collect()
}
