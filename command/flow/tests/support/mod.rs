use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static SEQ: AtomicU32 = AtomicU32::new(0);

/// 1 コミット済み（`base.txt`）の使い捨てリポジトリ。HOME と PATH を差し替え、実機の git 設定・
/// mise・flow の設定がテストに混ざらないようにする。
pub struct Repo {
    root: PathBuf,
}

pub struct Output {
    pub ok: bool,
    pub text: String,
}

impl Repo {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "flow-test-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("app")).unwrap();
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();

        let repo = Repo { root };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.write("base.txt", "base\n");
        repo.git(&["add", "base.txt"]);
        repo.git(&["commit", "-q", "-m", "init"]);
        repo
    }

    pub fn dir(&self) -> PathBuf {
        self.root.join("app")
    }

    pub fn write(&self, path: &str, text: &str) {
        fs::write(self.dir().join(path), text).unwrap();
    }

    #[allow(dead_code)]
    pub fn remove(&self, path: &str) {
        fs::remove_file(self.dir().join(path)).unwrap();
    }

    pub fn git(&self, args: &[&str]) -> String {
        let out = self
            .command("git")
            .args(args)
            .current_dir(self.dir())
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// `~/.config/flow/app.verify` を置く。
    #[allow(dead_code)]
    pub fn verify_file(&self, text: &str) {
        let dir = self.root.join("home/.config/flow");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("app.verify"), text).unwrap();
    }

    #[allow(dead_code)]
    pub fn home_file(&self, name: &str) -> String {
        fs::read_to_string(self.root.join("home").join(name)).unwrap_or_default()
    }

    /// PATH の先頭に置く `mise` の代役。
    #[allow(dead_code)]
    pub fn fake_mise(&self, script: &str) {
        let path = self.root.join("bin/mise");
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// リポジトリの外から `flow <sub> -C <リポジトリ> …` を実行する。
    pub fn flow(&self, args: &[&str]) -> Output {
        let out = self
            .command(env!("CARGO_BIN_EXE_flow"))
            .arg(args[0])
            .arg("-C")
            .arg(self.dir())
            .args(&args[1..])
            .current_dir("/")
            .output()
            .unwrap();
        Output {
            ok: out.status.success(),
            text: String::from_utf8_lossy(&out.stdout).into_owned()
                + &String::from_utf8_lossy(&out.stderr),
        }
    }

    fn command(&self, program: impl AsRef<Path>) -> Command {
        let mut c = Command::new(program.as_ref());
        c.env_clear()
            .env("HOME", self.root.join("home"))
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.root.join("bin").display()),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1");
        for who in ["AUTHOR", "COMMITTER"] {
            c.env(format!("GIT_{who}_NAME"), "t")
                .env(format!("GIT_{who}_EMAIL"), "t@example.com");
        }
        c
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
