import { assertEquals } from "@std/assert";
import { missingModels, parseInstalledModels, parseModelList } from "./ollama.ts";

Deno.test("parseModelList: 1 行 1 モデルを取り出し、コメントと空行を無視する", () => {
  const content = [
    "# 常用",
    "qwen3:14b",
    "",
    "gemma3:12b   # 日本語の言い換え用",
    "\r",
  ].join("\r\n");

  assertEquals(parseModelList(content), ["qwen3:14b", "gemma3:12b"]);
});

Deno.test("parseInstalledModels: ollama list の見出し行を除いて名前を取り出す", () => {
  const output = [
    "NAME          ID              SIZE      MODIFIED",
    "qwen3:14b     bdbd181c33f2    9.3 GB    2 days ago",
    "gemma3:12b    f4031aab637d    8.1 GB    3 weeks ago",
    "",
  ].join("\n");

  assertEquals(parseInstalledModels(output), ["qwen3:14b", "gemma3:12b"]);
});

Deno.test("parseInstalledModels: 1 つも無ければ空配列", () => {
  assertEquals(parseInstalledModels("NAME    ID    SIZE    MODIFIED\n"), []);
});

Deno.test("missingModels: 取得済みでない宣言だけを順序を保って返す", () => {
  assertEquals(
    missingModels(["qwen3:14b", "gemma3:12b", "gpt-oss:20b"], ["gemma3:12b"]),
    ["qwen3:14b", "gpt-oss:20b"],
  );
});

Deno.test("missingModels: タグを省いた宣言は :latest と同じものとみなす", () => {
  assertEquals(missingModels(["qwen3", "gemma3:latest"], ["qwen3:latest", "gemma3"]), []);
});
