/// 目印の行のあとに続く、期待値や場所の行数。
const FOLLOWING: usize = 3;
const MAX_LINES: usize = 40;
const MAX_CHARS: usize = 200;
/// 目印が 1 つも無いログで返す末尾の行数。
const TAIL: usize = 20;

const MARKS: [&str; 8] = [
    "error",
    "errors",
    "fail",
    "failed",
    "failure",
    "failures",
    "panicked",
    "exception",
];

/// 失敗したコマンドのログから、原因の書かれた行だけを抜き出す。
/// 目印になる語が無ければ末尾を返す。どのツールの出力かは問わない。
pub fn excerpt(log: &str) -> String {
    let log = strip_colors(log);
    let lines: Vec<&str> = log
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with("$ ") && !is_passing(l))
        .collect();

    let mut picked = Vec::new();
    let mut following = 0;
    for line in &lines {
        if is_failure(line) {
            following = FOLLOWING + 1;
        }
        if following > 0 {
            picked.push(*line);
            following -= 1;
        }
    }
    if picked.is_empty() {
        picked = lines[lines.len().saturating_sub(TAIL)..].to_vec();
    }

    let mut out: String = picked
        .iter()
        .take(MAX_LINES)
        .map(|l| l.chars().take(MAX_CHARS).collect::<String>() + "\n")
        .collect();
    if picked.len() > MAX_LINES {
        out += &format!("…ほか {} 行\n", picked.len() - MAX_LINES);
    }
    out
}

fn is_passing(line: &str) -> bool {
    line.ends_with("... ok") || line.trim_start().starts_with(['✓', '✔'])
}

/// 「0 errors」のような、無かったことの報告は失敗とみなさない。
fn is_failure(line: &str) -> bool {
    let mut previous = "";
    for word in line.split(|c: char| !c.is_alphanumeric() && c != '_') {
        if word.is_empty() {
            continue;
        }
        if previous != "0" && MARKS.iter().any(|m| word.eq_ignore_ascii_case(m)) {
            return true;
        }
        previous = word;
    }
    false
}

fn strip_colors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        if chars.next() == Some('[') {
            chars.by_ref().find(char::is_ascii_alphabetic);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_failure_and_drops_passing_tests() {
        let log = "\
$ cargo test
   Compiling thiserror v1.0.0
running 3 tests
test error_is_kept ... ok
test stops_at_limit ... FAILED
test parses ... ok

---- stops_at_limit stdout ----
thread 'stops_at_limit' panicked at src/retry.rs:41:5:
assertion `left == right` failed
  left: 5
 right: 6
note: run with `RUST_BACKTRACE=1`
";
        let got = excerpt(log);
        for want in [
            "test stops_at_limit ... FAILED",
            "src/retry.rs:41:5",
            "  left: 5",
            " right: 6",
        ] {
            assert!(got.contains(want), "{want} が無い:\n{got}");
        }
        for noise in ["thiserror", "error_is_kept", "$ cargo"] {
            assert!(!got.contains(noise), "{noise} が残っている:\n{got}");
        }
    }

    #[test]
    fn ignores_zero_counts() {
        let log = "Found 0 errors.\nTests: 0 failed, 3 passed\nsrc/a.ts(1,2): error TS2322: bad\n";
        assert_eq!(excerpt(log), "src/a.ts(1,2): error TS2322: bad\n");
    }

    #[test]
    fn keeps_counts_that_end_with_zero() {
        assert_eq!(excerpt("Tests: 10 failed\n"), "Tests: 10 failed\n");
    }

    #[test]
    fn strips_colors() {
        assert_eq!(
            excerpt("\x1b[31mERROR\x1b[0m in src/a.ts\n"),
            "ERROR in src/a.ts\n"
        );
    }

    #[test]
    fn falls_back_to_the_tail() {
        let log: String = (1..=100).map(|n| format!("line {n}\n")).collect();
        let got = excerpt(&log);
        assert!(got.ends_with("line 100\n"));
        assert_eq!(got.lines().count(), TAIL);
    }

    #[test]
    fn caps_the_length_and_says_how_much_is_left() {
        let log: String = (1..=100).map(|n| format!("error {n}\n")).collect();
        let got = excerpt(&log);
        assert!(got.starts_with("error 1\n"));
        assert!(got.ends_with("…ほか 60 行\n"), "{got}");
    }

    #[test]
    fn cuts_a_very_long_line() {
        let got = excerpt(&format!("error {}\n", "あ".repeat(5000)));
        assert!(got.chars().count() < 250);
    }
}
