mod support;

use support::Repo;

/// `verify` と `web:test` と `publish` を持つ mise。呼ばれた内容を `~/ran` に残す。
const MISE: &str = r#"
case "$1" in
  tasks) echo '[{"name":"verify"},{"name":"web:test"},{"name":"publish"}]' ;;
  run) echo "run $2" >> "$HOME/ran" ;;
  exec) echo exec >> "$HOME/ran"; shift 2; exec "$@" ;;
esac"#;

fn changed() -> Repo {
    let repo = Repo::new();
    repo.write("base.txt", "changed\n");
    repo
}

#[test]
fn verifies_before_committing() {
    let repo = changed();
    repo.verify_file("# 説明\n\ntrue\ngrep -q changed base.txt\n");

    let out = repo.flow(&["commit", "-m", "fix: x", "base.txt"]);

    assert!(out.ok, "{}", out.text);
    assert!(out.text.contains("）検証 verify ok "), "{}", out.text);
    assert_eq!(out.text.lines().count(), 1, "{}", out.text);
}

#[test]
fn does_not_commit_when_verification_fails() {
    let repo = changed();
    repo.verify_file("echo noise\necho 'error: bad' && false\ntouch reached\n");
    let before = repo.git(&["rev-parse", "HEAD"]);

    let out = repo.flow(&["commit", "-m", "fix: x", "base.txt"]);

    assert!(!out.ok);
    assert!(
        out.text
            .starts_with("検証 verify が失敗（コミットしていない）\nerror: bad\n全文: /tmp/flow/"),
        "{}",
        out.text
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "");
    assert!(!repo.dir().join("reached").exists());
}

#[test]
fn tells_which_other_files_verification_rewrote() {
    let repo = changed();
    repo.write("other.txt", "before\n");
    repo.git(&["add", "other.txt"]);
    repo.git(&["commit", "-q", "-m", "other"]);
    repo.verify_file("echo formatted > base.txt\necho formatted > other.txt\n");

    let out = repo.flow(&["commit", "-m", "fix: x", "base.txt"]);

    assert!(out.ok, "{}", out.text);
    assert_eq!(repo.git(&["show", "HEAD:base.txt"]), "formatted");
    assert!(
        out.text
            .ends_with("検証中に変わった（未コミット）: other.txt\n"),
        "{}",
        out.text
    );
}

#[test]
fn uses_the_mise_task_and_commits_in_its_environment() {
    let repo = changed();
    repo.fake_mise(MISE);

    let out = repo.flow(&["commit", "-m", "fix: x", "base.txt"]);

    assert!(out.text.contains("検証 verify ok"), "{}", out.text);
    assert_eq!(repo.home_file("ran"), "run verify\nexec\n");
}

#[test]
fn runs_the_named_tasks() {
    let repo = changed();
    repo.fake_mise(MISE);

    let out = repo.flow(&["commit", "-m", "fix: x", "--verify", "web:test", "base.txt"]);

    assert!(out.text.contains("検証 web:test ok"), "{}", out.text);
    assert_eq!(repo.home_file("ran"), "run web:test\nexec\n");
}

#[test]
fn refuses_tasks_that_are_not_verification_or_do_not_exist() {
    for name in ["publish", "web:lint"] {
        let repo = changed();
        repo.fake_mise(MISE);
        let before = repo.git(&["rev-parse", "HEAD"]);

        let out = repo.flow(&["commit", "-m", "fix: x", "--verify", name, "base.txt"]);

        assert!(!out.ok, "{name}");
        assert!(out.text.contains(name), "{}", out.text);
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    }
}

#[test]
fn does_not_skip_verification_when_mise_is_broken() {
    let repo = changed();
    repo.fake_mise("echo 'not trusted' >&2; exit 1");

    let out = repo.flow(&["commit", "-m", "fix: x", "base.txt"]);

    assert!(!out.ok);
    assert!(out.text.contains("not trusted"), "{}", out.text);
}
