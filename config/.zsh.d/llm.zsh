# ========================================
# ローカル LLM（ollama）
# ========================================

# ask <指示>: ローカルのモデルに 1 回だけ投げる。stdin を渡すと指示の前に入力として付く。
#   ask "正規表現で日付を拾うには"
#   git diff --staged | ask "コミットメッセージ案を日本語で"
# モデルは ARK_LLM_MODEL、未設定なら ~/.config/ark/ollama-models の先頭の宣言を使う。
if hash ollama 2>/dev/null; then
    ask() {
        local model="${ARK_LLM_MODEL:-$(sed -e 's/#.*//' -e '/^[[:space:]]*$/d' "$HOME/.config/ark/ollama-models" 2>/dev/null | head -n 1 | tr -d '[:space:]')}"
        if [ -z "$model" ]; then
            echo "ask: モデルが決まりません（ARK_LLM_MODEL か ~/.config/ark/ollama-models で宣言する）" >&2
            return 1
        fi
        ollama run "$model" "$*"
    }
fi
