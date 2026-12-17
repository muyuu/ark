use std::path::Path;
use std::process::Command;

pub fn is_installed() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join("mise").is_file()))
}

pub fn command(dir: &Path) -> Command {
    let mut c = Command::new("mise");
    c.current_dir(dir);
    c
}

/// `program` を、そのリポジトリの mise のツールが見える状態で起動するコマンドにする。
/// git のフックも node などを見つけられるようになる。mise が無ければそのまま起動する。
pub fn wrap(dir: &Path, program: &str) -> Command {
    if is_installed() {
        let mut c = command(dir);
        c.args(["exec", "--", program]);
        return c;
    }
    let mut c = Command::new(program);
    c.current_dir(dir);
    c
}
