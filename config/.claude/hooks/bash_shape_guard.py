#!/usr/bin/env python3
"""Bash の PreToolUse hook。静的に判定できない形のコマンドを理由付きで deny する。

Claude Code は連結・変数展開・コマンド置換・複数行などを含むコマンドを allow ルールで
照合できず、毎回許可を求める。ここで deny して書き直しを促し、許可待ちで止まらないようにする。
末尾に `# allow-compound` を付けたコマンドは素通しし、通常の許可フローに任せる。
"""

import json
import re
import sys

ESCAPE_HATCH = "# allow-compound"

REASON = (
    "このコマンドは許可ルールで判定できない形のため実行しませんでした（{what}）。"
    "1 回の Bash に 1 コマンドだけ書き直してください: cd せず `git -C <絶対パス>` 等で対象を渡す、"
    "変数を使わず絶対パスを直書きする、独立したコマンドは別々の Bash 呼び出しで並べて投げる。"
    "PATH=… や X=… の前置で環境やツールの版を合わせたいときは `mise -C <絶対パス> exec <tool>@<版> -- <コマンド>` を使う。"
    "ファイル閲覧は Read ツール、検索は Grep ツール（無ければ grep / rg を単体で）を使う。"
    "どうしても複合コマンドが必要なら末尾に `" + ESCAPE_HATCH + "` を付ける（ユーザーに許可を求める）。"
)

CONTROL_FLOW = re.compile(r"\s*(for|while|until|if|case)\b")
ASSIGNMENT = re.compile(r"\s*[A-Za-z_][A-Za-z0-9_]*=")
NESTED_SHELL = re.compile(r"\s*((ba|z)?sh\s+-\w*c\b|eval\b)")
VARIABLE = re.compile(r"\$[A-Za-z_{(]")


def violation(command: str) -> str | None:
    """問題の種類を返す。問題なければ None。"""
    if command.rstrip().endswith(ESCAPE_HATCH):
        return None
    if CONTROL_FLOW.match(command):
        return "for/while/if などの制御構文"
    if ASSIGNMENT.match(command):
        return "変数代入"
    if NESTED_SHELL.match(command):
        return "sh -c / eval によるシェルの入れ子"

    quote = None
    i = 0
    while i < len(command):
        c = command[i]
        nxt = command[i + 1] if i + 1 < len(command) else ""

        if quote == "'":
            if c == "'":
                quote = None
            i += 1
            continue

        if c == "\\":
            i += 2
            continue
        if c == "`":
            return "バッククォートのコマンド置換"
        if c == "$" and VARIABLE.match(command, i):
            return "変数展開・コマンド置換"

        if quote == '"':
            if c == '"':
                quote = None
            i += 1
            continue

        if c in ("'", '"'):
            quote = c
        elif c == "\n":
            return "複数行"
        elif c == ";":
            return "`;` での連結"
        elif c in "&|" and nxt == c:
            return f"`{c}{c}` での連結"
        elif c == "<" and nxt == "<":
            return "ヒアドキュメント"
        i += 1
    return None


def main() -> None:
    payload = json.load(sys.stdin)
    command = payload.get("tool_input", {}).get("command", "")
    what = violation(command)
    if what is None:
        return
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": REASON.format(what=what),
            }
        },
        sys.stdout,
        ensure_ascii=False,
    )


if __name__ == "__main__":
    main()
