# notibird 🕊️

> 飛鴿傳書 — 包裝一條命令，跑完後透過 [Pushover](https://pushover.net) 把結果推送到你的手機。

**notify + bird** → 飛鴿。命令跑完，飛鴿即出。

**語言：** [English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文**

---

## 為什麼

長任務（建置、測試、訓練、部署、`rsync`）跑完需要有人注意。`notibird` 把它變成「跑完自己來敲你手機」，你切去做別的事就好。

## 安裝

```bash
cargo install --path .
# 或: cargo install --git https://github.com/wangyuyan-agent/notibird
```

## 使用

先設定 [Pushover](https://pushover.net) 憑證：

```bash
export PUSHOVER_TOKEN=your_app_token
export PUSHOVER_USER=your_user_key
```

然後包命令：

```bash
# 基礎：跑完就推
notibird -- cargo build --release

# 只在失敗時推（成功不打擾）
notibird --only-on-fail -- make test

# 耗時 ≥ 60 秒才推（過濾短命令噪音）
notibird --min-duration 60 -- rsync -av src/ dst/

# 多台機器用前綴區分來源
notibird --title-prefix mac-mini -- long-job.sh

# 高優先權（繞過手機靜音）
notibird --priority 1 -- ./deploy.sh prod

# 強制語言（en / zh-CN / zh-TW）
notibird --lang zh-TW -- cargo build
```

> 第一個 `--` 是 clap 的分隔符，告訴 notibird 「後面全部當被執行命令，不要解析」。強烈建議一律加上，避免與 notibird 自身選項衝突。

## 選項

| Flag | 說明 | 預設 |
|---|---|---|
| `--only-on-fail` | 僅失敗（退出碼非 0）才通知 | false |
| `--min-duration <SECS>` | 耗時 ≥N 秒才通知 | 0 |
| `--title-prefix <PREFIX>` | 訊息標題前綴 | 無 |
| `--priority <N>` | Pushover 優先權（-2..2） | 無 |
| `--lang <CODE>` | 通知語言 — `en` / `zh` / `zh-CN` / `zh-TW` | 依 `$LANG` 自動偵測 |

## 環境變數

- `PUSHOVER_TOKEN`（必要）：Pushover Application API Token
- `PUSHOVER_USER`（必要）：Pushover User Key
- `LANG` / `LC_ALL`：自動偵測 —— `zh_TW` / `zh-Hant` → 繁中；其他 `zh*` → 簡中；否則英文

## 退出碼

與被包裝命令的退出碼一致。進程啟動失敗時退出碼為 `127`。

## i18n

所有面向使用者的字串集中於 [`locales/app.yml`](locales/app.yml)，由 [`rust-i18n`](https://crates.io/crates/rust-i18n) 在編譯期載入。加一種新語言三步：

1. 在 `locales/app.yml` 每條下加一欄（例如 `ja:`）。
2. 在 [`src/lang.rs`](src/lang.rs) 加一個 `Lang::Ja` variant，補 `parse` / `detect` / `code`。
3. 重新編譯 —— 執行期程式碼不用動。

## 授權

MIT

---

🕊️ 一飛即達。
