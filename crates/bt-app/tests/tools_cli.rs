//! #1196: `kkaebi +tools`를 실제 실행 파일로 돌린다. 창은 뜨지 않고 아무것도 설치하지 않는다.
//! HOME과 PATH 대신 쓰는 `KKAEBI_TOOLS_PATH`를 임시 폴더로 바꿔 사용자의 진짜 환경을 보지 않는다
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bt-tools-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[cfg(unix)]
fn exe(dir: &Path, name: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(dir.join(name), "#!/bin/sh\nexit 99\n").unwrap();
    std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(not(unix))]
fn exe(dir: &Path, name: &str) {
    std::fs::write(dir.join(format!("{name}.exe")), "x").unwrap();
}

fn run(home: &Path, bin: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kkaebi"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("SHELL", "/bin/zsh")
        .env("KKAEBI_TOOLS_PATH", bin)
        .output()
        .unwrap()
}

#[test]
fn json_reports_installed_and_rc_done() {
    let home = tmp("json-h");
    let bin = tmp("json-b");
    exe(&bin, "fzf");
    std::fs::write(home.join(".zshrc"), "source <(fzf --zsh)\n").unwrap();
    let o = run(&home, &bin, &["+tools", "--json"]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(text.lines().count(), 1);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["version"], 1);
    assert_eq!(v["shell"], "zsh");
    assert_eq!(v["rc_file"], "~/.zshrc");
    let tools = v["tools"].as_array().unwrap();
    let ids: Vec<&str> = tools.iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["starship", "fzf", "lazygit", "btop", "yazi"]);
    let fzf = &tools[1];
    assert_eq!(fzf["installed"], true);
    assert_eq!(fzf["rc_done"], true);
    assert_eq!(tools[0]["installed"], false);
    assert_eq!(tools[0]["rc_done"], false);
}

#[test]
fn tsv_has_header_rc_and_five_tools() {
    let home = tmp("tsv-h");
    let bin = tmp("tsv-b");
    // 윈도우는 brew를 보지 않는다(scoop, winget 순). 운영체제마다 첫 관리자를 놓는다
    let (manager, starship, yazi) = if cfg!(windows) {
        ("scoop", "scoop install starship", "scoop install yazi")
    } else {
        ("brew", "brew install starship", "brew install yazi")
    };
    exe(&bin, manager);
    let o = run(&home, &bin, &["+tools", "--tsv"]);
    assert_eq!(o.status.code(), Some(0));
    let text = String::from_utf8(o.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "#kkaebi-tools 1");
    assert_eq!(lines[1], format!("rc\t{}", home.join(".zshrc").display()));
    assert_eq!(lines.len(), 7);
    let want_starship = format!("tool\tstarship\t0\t{starship}\teval \"$(starship init zsh)\"");
    let want_yazi = format!("tool\tyazi\t0\t{yazi}\t-");
    assert!(lines.contains(&want_starship.as_str()), "{text}");
    assert!(lines.contains(&want_yazi.as_str()), "{text}");
}

#[test]
fn plain_table_and_bad_args() {
    let home = tmp("plain-h");
    let bin = tmp("plain-b");
    let o = run(&home, &bin, &["+tools"]);
    assert_eq!(o.status.code(), Some(0));
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("starship") && text.contains("yazi"));
    let o = run(&home, &bin, &["+tools", "--nope"]);
    assert_eq!(o.status.code(), Some(1));
    let o = run(&home, &bin, &["+tools", "--json", "--tsv"]);
    assert_eq!(o.status.code(), Some(1));
}
