# notibird 🕊️

> 飞鸽传书 — 包装一条命令，跑完后通过 [Pushover](https://pushover.net) 把结果推送到你的手机。

**notify + bird** → 飞鸽。命令跑完，飞鸽即出。

**语言：** [English](README.md) · **简体中文** · [繁體中文](README.zh-TW.md)

---

## 为什么

长任务（构建、测试、训练、部署、`rsync`）跑完需要人工关注。`notibird` 把它变成"跑完自己来敲你手机"，你切去干别的就好。

## 安装

```bash
cargo install --path .
# 或: cargo install --git https://github.com/wangyuyan-agent/notibird
```

## 使用

先设置 [Pushover](https://pushover.net) 凭证：

```bash
export PUSHOVER_TOKEN=your_app_token
export PUSHOVER_USER=your_user_key
```

然后包命令：

```bash
# 基础：跑完就推
notibird -- cargo build --release

# 只在失败时推（成功不打扰）
notibird --only-on-fail -- make test

# 至少耗时 60 秒才推（过滤短命令噪声）
notibird --min-duration 60 -- rsync -av src/ dst/

# 多台机器用前缀区分来源
notibird --title-prefix mac-mini -- long-job.sh

# 高优先级（会绕过手机静音）
notibird --priority 1 -- ./deploy.sh prod

# 强制语言（en / zh-CN / zh-TW）
notibird --lang zh-CN -- cargo build
```

> 第一个 `--` 是 clap 的分隔符，告诉 notibird "后面全部当被执行命令，不要解析"。强烈建议始终加上，避免与 notibird 自身选项冲突。

## 选项

| Flag | 说明 | 默认 |
|---|---|---|
| `--only-on-fail` | 仅失败（退出码非 0）才通知 | false |
| `--min-duration <SECS>` | 耗时 ≥N 秒才通知 | 0 |
| `--title-prefix <PREFIX>` | 消息标题前缀 | 无 |
| `--priority <N>` | Pushover 优先级（-2..2） | 无 |
| `--lang <CODE>` | 通知语言 — `en` / `zh` / `zh-CN` / `zh-TW` | 按 `$LANG` 自动检测 |

## 环境变量

- `PUSHOVER_TOKEN`（必需）：Pushover Application API Token
- `PUSHOVER_USER`（必需）：Pushover User Key
- `LANG` / `LC_ALL`：自动识别 —— `zh_TW` / `zh-Hant` → 繁中；其他 `zh*` → 简中；否则英文

## 退出码

与被包装命令的退出码一致。进程启动失败时退出码 `127`。

## i18n

所有面向用户的字符串集中在 [`locales/app.yml`](locales/app.yml)，由 [`rust-i18n`](https://crates.io/crates/rust-i18n) 在编译期加载。加一种新语言三步：

1. 在 `locales/app.yml` 每一条下加一列（比如 `ja:`）。
2. 在 [`src/lang.rs`](src/lang.rs) 加一个 `Lang::Ja` variant，补 `parse` / `detect` / `code`。
3. 重编译 —— 运行时代码不用动。

## 许可

MIT

---

🕊️ 一飞即达。
