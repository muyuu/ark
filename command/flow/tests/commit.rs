mod support;

use support::Repo;

#[test]
fn commits_only_the_given_files() {
    let repo = Repo::new();
    repo.write("mine.txt", "mine\n");
    repo.write("other.txt", "other\n");
    repo.git(&["add", "other.txt"]);

    let out = repo.flow(&["commit", "-m", "feat(x): 追加", "mine.txt"]);

    assert!(out.ok, "{}", out.text);
    assert_eq!(
        repo.git(&["show", "--format=%s", "--name-only", "HEAD"]),
        "feat(x): 追加\n\nmine.txt"
    );
    assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "other.txt");
}

#[test]
fn reports_the_commit_in_one_line() {
    let repo = Repo::new();
    repo.write("base.txt", "one\ntwo\n");

    let out = repo.flow(&["commit", "-m", "fix(x): 直す", "-m", "本文", "base.txt"]);

    let hash = repo.git(&["rev-parse", "--short", "HEAD"]);
    assert_eq!(
        out.text,
        format!("{hash} fix(x): 直す（1 ファイル +2 -1）検証なし\n")
    );
    assert_eq!(repo.git(&["show", "-s", "--format=%b", "HEAD"]), "本文");
}

#[test]
fn commits_a_deleted_file() {
    let repo = Repo::new();
    repo.remove("base.txt");

    let out = repo.flow(&["commit", "-m", "chore: 消す", "base.txt"]);

    assert!(out.ok, "{}", out.text);
    assert_eq!(repo.git(&["ls-tree", "--name-only", "HEAD"]), "");
}

#[test]
fn commits_a_deletion_that_is_already_staged() {
    let repo = Repo::new();
    repo.git(&["rm", "-q", "base.txt"]);

    let out = repo.flow(&["commit", "-m", "chore: 消す", "base.txt"]);

    assert!(out.ok, "{}", out.text);
    assert_eq!(repo.git(&["ls-tree", "--name-only", "HEAD"]), "");
}

#[test]
fn fails_with_the_reason_when_git_refuses() {
    let repo = Repo::new();
    let before = repo.git(&["rev-parse", "HEAD"]);

    let out = repo.flow(&["commit", "-m", "feat: x", "missing.txt"]);

    assert!(!out.ok);
    assert!(out.text.contains("missing.txt"), "{}", out.text);
    assert!(out.text.contains("コミットしていない"), "{}", out.text);
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
}
