use std::cell::Cell;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};

/// 実行したコマンドの出力をためるファイル。
pub struct Log {
    path: PathBuf,
    last_start: Cell<u64>,
}

impl Log {
    pub fn create() -> Result<Self> {
        // macOS の temp_dir は読む側に許可が要る場所になるため、/tmp に固定する。
        let dir = Path::new("/tmp/flow");
        fs::create_dir_all(dir).context("ログの置き場を作れない")?;
        let path = dir.join(format!("{}.log", std::process::id()));
        File::create(&path).with_context(|| format!("{} を作れない", path.display()))?;
        Ok(Log {
            path,
            last_start: Cell::new(0),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// コマンドを実行して成否を返す。出力は端末に出さず、ログに追記する。
    pub fn run(&self, command: &mut Command) -> Result<bool> {
        let mut out = OpenOptions::new().append(true).open(&self.path)?;
        self.last_start.set(out.metadata()?.len());
        writeln!(out, "$ {}", describe(command))?;

        // パイプで受けると、git が裏で起動する maintenance が握り続けて終わらないことがある。
        let status = command
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(out)
            .status()
            .with_context(|| format!("{} を起動できない", describe(command)))?;
        Ok(status.success())
    }

    /// 最後に実行したコマンドの出力。
    pub fn last_output(&self) -> String {
        let bytes = fs::read(&self.path).unwrap_or_default();
        let from = (self.last_start.get() as usize).min(bytes.len());
        String::from_utf8_lossy(&bytes[from..]).into_owned()
    }

    pub fn discard(self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn describe(command: &Command) -> String {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}
