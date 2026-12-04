#!/usr/bin/env python3
"""PermissionRequest hook。許可ダイアログが出た呼び出しを ~/.claude/permission-requests.jsonl に追記する。

transcript には許可ダイアログが出たかどうかが残らないため、許可ルールの見直し材料としてここに記録する。
判定には関与しない（何も出力しない）。
"""

import json
import os
import sys
from datetime import datetime

LOG = os.path.expanduser("~/.claude/permission-requests.jsonl")


def main() -> None:
    payload = json.load(sys.stdin)
    entry = {
        "ts": datetime.now().isoformat(timespec="seconds"),
        "session_id": payload.get("session_id"),
        "cwd": payload.get("cwd"),
        "tool_name": payload.get("tool_name"),
        "tool_input": payload.get("tool_input"),
    }
    with open(LOG, "a", encoding="utf-8") as f:
        f.write(json.dumps(entry, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
