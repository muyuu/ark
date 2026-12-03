import { join } from "@std/path";
import { $ } from "@david/dax";
import { readTextOr } from "./fs.ts";
import { log } from "./logger.ts";
import { report } from "./report.ts";

/**
 * 取得するモデルの宣言ファイル（machine-local）。載せられるモデルの大きさはマシンの
 * メモリ・VRAM で決まるので、repo ではなくマシンごとに持つ。
 */
export function modelsConfigPath(homeDir: string): string {
  return join(homeDir, ".config", "ark", "ollama-models");
}

/** 宣言されたモデル。宣言ファイルが無ければ空配列。 */
export async function loadDeclaredModels(homeDir: string): Promise<string[]> {
  return parseModelList(await readTextOr(modelsConfigPath(homeDir), ""));
}

/**
 * 取得済みのモデル。ollama が無いかサーバに繋がらなければ undefined。
 *
 * 導入直後はサーバの起動が間に合わないことがあるので、数秒だけ待ってから諦める。
 */
export async function listInstalledModels(): Promise<string[] | undefined> {
  if (!(await $.commandExists("ollama"))) return undefined;

  for (let attempt = 0; attempt < 5; attempt++) {
    const result = await $`ollama list`.quiet().noThrow();
    if (result.code === 0) return parseInstalledModels(result.stdout);
    await $.sleep(1000);
  }
  return undefined;
}

/**
 * 宣言されたモデルのうち未取得の物を `ollama pull` で取得する。宣言が無ければ何もしない。
 *
 * 取得済みのモデルは更新しない（1 つ数 GB あり、`ark update` のたびに確認すると重いため）。
 * 1 つ取得できなくても止めず、入らなかった物は report に残す。
 */
export async function installOllamaModels(homeDir: string): Promise<void> {
  const declared = await loadDeclaredModels(homeDir);
  if (declared.length === 0) return;

  const installed = await listInstalledModels();
  if (installed === undefined) {
    log.warning(
      "⚠️ ollama のサーバに接続できないため、モデルを取得できません（ollama を起動して再実行）",
    );
    report.record("ollama", "サーバに接続できません");
    return;
  }

  for (const name of missingModels(declared, installed)) {
    log.info(`🦙 モデルを取得しています: ${name}`);
    if ((await $`ollama pull ${name}`.noThrow()).code !== 0) report.record("ollama", name);
  }
}

/** モデル宣言ファイルを 1 行 1 モデルの名前のリストに解釈する。`#` 以降はコメント。 */
export function parseModelList(content: string): string[] {
  return content
    .split("\n")
    // `$` は付けない（CRLF の行末 \r でコメント除去が外れるため）
    .map((line) => line.replace(/#.*/, "").trim())
    .filter((line) => line.length > 0);
}

/** `ollama list` の出力から取得済みモデルの名前を読む。先頭の見出し行は名前ではないので除く。 */
export function parseInstalledModels(output: string): string[] {
  return output
    .split("\n")
    .slice(1)
    .map((line) => line.trim().split(/\s+/)[0])
    .filter((name) => name.length > 0);
}

/**
 * ollama はタグを省いた名前を `:latest` として扱う。宣言と `ollama list` の表記ゆれを吸収する。
 * タグは最後の `/` より後ろの `:` だけを見る（レジストリのポート番号と取り違えないため）。
 */
function withTag(name: string): string {
  const base = name.slice(name.lastIndexOf("/") + 1);
  return base.includes(":") ? name : `${name}:latest`;
}

/** 宣言のうち取得されていないモデル。宣言の順序を保つ。 */
export function missingModels(declared: string[], installed: string[]): string[] {
  const have = new Set(installed.map(withTag));
  return declared.filter((name) => !have.has(withTag(name)));
}
