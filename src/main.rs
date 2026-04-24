use std::env;
use std::process::Command;
use std::time::Instant;

use clap::Parser;
use rust_i18n::t;

mod lang;
use lang::Lang;

// Load all YAML files under `locales/` at compile time.
// Missing keys in the active locale fall back to `en`.
rust_i18n::i18n!("locales", fallback = "en");

#[derive(Parser, Debug)]
#[command(
    name = "notibird",
    version,
    about = "飞鸽传书 — 命令跑完给手机推送 Pushover / Run a command and push the result via Pushover",
    long_about = "\
包装一条命令，跑完后按结果发送 Pushover。需 env: PUSHOVER_TOKEN / PUSHOVER_USER。
Wrap a command; once it exits, send its result via Pushover. Requires env: PUSHOVER_TOKEN / PUSHOVER_USER."
)]
struct Args {
    /// 只在命令失败时发送 / Only notify on failure
    #[arg(long)]
    only_on_fail: bool,

    /// 耗时 >= N 秒才发送 / Only notify when duration >= N seconds
    #[arg(long, value_name = "SECS", default_value_t = 0)]
    min_duration: u64,

    /// 标题前缀（区分多台机器） / Title prefix (useful for multi-host setups)
    #[arg(long, value_name = "PREFIX")]
    title_prefix: Option<String>,

    /// 覆盖 Pushover priority (-2..2)
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    priority: Option<i32>,

    /// 通知语言 / Notification language (en|zh|zh-CN|zh-TW). Defaults to LANG.
    #[arg(long, value_name = "LANG")]
    lang: Option<String>,

    /// 被执行的命令及其参数 / The command to execute
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    cmd: Vec<String>,
}

fn main() {
    let args = Args::parse();

    let l = args
        .lang
        .as_deref()
        .and_then(Lang::parse)
        .unwrap_or_else(Lang::detect);
    l.apply();

    let (cmd_name, cmd_args) = args.cmd.split_first().expect("clap 保证非空");
    let cmd_str = args.cmd.join(" ");

    eprintln!("{}", t!("launch", cmd = &cmd_str));
    let start = Instant::now();

    let status = match Command::new(cmd_name).args(cmd_args).status() {
        Ok(s) => s,
        Err(e) => {
            let err_s = e.to_string();
            eprintln!("{}", t!("spawn_fail", err = &err_s));
            let body = format!(
                "{}{}",
                t!("body", cmd = &cmd_str, exit = -1, elapsed = 0),
                t!("body_error_suffix", err = &err_s),
            );
            let title = prefix_title(&args, t!("not_started_title", name = cmd_name).to_string());
            let _ = send_pushover(&title, &body, args.priority);
            std::process::exit(127);
        }
    };

    let elapsed = start.elapsed().as_secs();
    let exit_code = status.code().unwrap_or(-1);
    let success = exit_code == 0;

    let should_send = !(args.only_on_fail && success) && elapsed >= args.min_duration;
    if should_send {
        let title = prefix_title(
            &args,
            if success {
                t!("success_title", name = cmd_name).to_string()
            } else {
                t!("failure_title", name = cmd_name).to_string()
            },
        );
        let body = t!(
            "body",
            cmd = &cmd_str,
            exit = exit_code,
            elapsed = elapsed
        )
        .to_string();

        match send_pushover(&title, &body, args.priority) {
            Ok(()) => eprintln!("{}", t!("delivered")),
            Err(e) => eprintln!("{}", t!("delivery_fail", err = &e)),
        }
    }

    std::process::exit(exit_code);
}

fn prefix_title(args: &Args, title: String) -> String {
    match args.title_prefix.as_deref() {
        Some(p) => format!("[{}] {}", p, title),
        None => title,
    }
}

fn send_pushover(title: &str, body: &str, priority: Option<i32>) -> Result<(), String> {
    let token =
        env::var("PUSHOVER_TOKEN").map_err(|_| t!("env_missing", name = "PUSHOVER_TOKEN").to_string())?;
    let user =
        env::var("PUSHOVER_USER").map_err(|_| t!("env_missing", name = "PUSHOVER_USER").to_string())?;

    let prio_str = priority.map(|p| p.to_string());
    let mut form: Vec<(&str, &str)> = vec![
        ("token", token.as_str()),
        ("user", user.as_str()),
        ("title", title),
        ("message", body),
    ];
    if let Some(ref s) = prio_str {
        form.push(("priority", s.as_str()));
    }

    let resp = ureq::post("https://api.pushover.net/1/messages.json")
        .send_form(&form)
        .map_err(|e| t!("http_failed", err = &e.to_string()).to_string())?;

    if resp.status() != 200 {
        return Err(t!("non_200", status = resp.status()).to_string());
    }
    Ok(())
}
