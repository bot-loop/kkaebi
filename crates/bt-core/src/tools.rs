//! 추천 도구 목록(#1196). `kkaebi +tools`가 사람용 표, JSON, TSV로 내보낸다.
//! 이 모듈은 아무것도 실행하지 않고 다른 프로그램의 설정 파일을 쓰지 않는다.
//! 설치 여부는 PATH의 폴더에서 실행 권한이 있는 일반 파일을 찾아 보기만 한다.
//! 환경과 파일 시스템은 `Env`로 받아 시험이 임시 폴더로 돈다

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// 운영체제(패키지 관리자 고르는 순서가 다르다)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Linux,
    Windows,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::MacOs
        } else {
            Os::Linux
        }
    }
}

/// 추천 도구 하나
pub struct Tool {
    pub id: &'static str,
    pub bin: &'static str,
    pub summary: &'static str,
    pub homepage: &'static str,
    /// `(셸, 셸 설정 파일 끝에 걸 줄)`
    pub rc: &'static [(&'static str, &'static str)],
}

/// 도구 목록(첫 판)
pub const TOOLS: &[Tool] = &[
    Tool {
        id: "starship",
        bin: "starship",
        summary: "셸 프롬프트",
        homepage: "https://starship.rs",
        rc: &[
            ("zsh", "eval \"$(starship init zsh)\""),
            ("bash", "eval \"$(starship init bash)\""),
            ("fish", "starship init fish | source"),
        ],
    },
    Tool {
        id: "fzf",
        bin: "fzf",
        summary: "퍼지 찾기",
        homepage: "https://github.com/junegunn/fzf",
        rc: &[
            ("zsh", "source <(fzf --zsh)"),
            ("bash", "eval \"$(fzf --bash)\""),
            ("fish", "fzf --fish | source"),
        ],
    },
    Tool {
        id: "lazygit",
        bin: "lazygit",
        summary: "git 화면",
        homepage: "https://github.com/jesseduffield/lazygit",
        rc: &[],
    },
    Tool {
        id: "btop",
        bin: "btop",
        summary: "자원 보기",
        homepage: "https://github.com/aristocratos/btop",
        rc: &[],
    },
    Tool {
        id: "yazi",
        bin: "yazi",
        summary: "파일 관리",
        homepage: "https://github.com/sxyazi/yazi",
        rc: &[],
    },
];

/// `(패키지 관리자, 도구 id, 설치 명령)`. 없는 쌍은 "명령 없음"이다.
/// 패키지 이름은 2026-12-17에 각 저장소의 공식 페이지로 확인한 것만 넣었다(실제 설치는 해 보지 않았다).
/// - brew: homebrew/core. pacman: Arch extra
/// - apt: Debian 13과 Ubuntu 24.04 둘 다에 있는 것만(starship·lazygit은 Debian에만 있어 뺐다)
/// - dnf: Fedora 공식 저장소(COPR 제외). scoop: main 버킷만(lazygit은 extras라 뺐다)
/// - 윈도우의 btop 패키지는 다른 프로젝트(btop4win)라 넣지 않았다
pub const INSTALL: &[(&str, &str, &str)] = &[
    ("brew", "starship", "brew install starship"),
    ("brew", "fzf", "brew install fzf"),
    ("brew", "lazygit", "brew install lazygit"),
    ("brew", "btop", "brew install btop"),
    ("brew", "yazi", "brew install yazi"),
    ("pacman", "starship", "sudo pacman -S starship"),
    ("pacman", "fzf", "sudo pacman -S fzf"),
    ("pacman", "lazygit", "sudo pacman -S lazygit"),
    ("pacman", "btop", "sudo pacman -S btop"),
    ("pacman", "yazi", "sudo pacman -S yazi"),
    ("apt", "fzf", "sudo apt install fzf"),
    ("apt", "btop", "sudo apt install btop"),
    ("dnf", "fzf", "sudo dnf install fzf"),
    ("dnf", "lazygit", "sudo dnf install lazygit"),
    ("dnf", "btop", "sudo dnf install btop"),
    ("scoop", "starship", "scoop install starship"),
    ("scoop", "fzf", "scoop install fzf"),
    ("scoop", "yazi", "scoop install yazi"),
    ("winget", "starship", "winget install --id Starship.Starship -e"),
    ("winget", "fzf", "winget install --id junegunn.fzf -e"),
    ("winget", "lazygit", "winget install --id JesseDuffield.lazygit -e"),
    ("winget", "yazi", "winget install --id sxyazi.yazi -e"),
];

/// 운영체제별로 PATH에서 찾아 볼 패키지 관리자(앞이 먼저)
pub fn managers(os: Os) -> &'static [&'static str] {
    match os {
        Os::MacOs => &["brew"],
        Os::Linux => &["pacman", "apt", "dnf", "brew"],
        Os::Windows => &["scoop", "winget"],
    }
}

/// 읽어 온 환경(시험은 직접 채운다)
pub struct Env {
    pub os: Os,
    pub home: Option<PathBuf>,
    /// `$SHELL` 값
    pub shell: Option<String>,
    pub zdotdir: Option<PathBuf>,
    /// 실행 파일을 찾을 폴더(`KKAEBI_TOOLS_PATH` 또는 PATH)
    pub path: Vec<PathBuf>,
    /// PATH 다음에 볼 잘 알려진 설치 폴더(`well_known_dirs`). `KKAEBI_TOOLS_PATH`를 주면 비어 있다
    pub extra: Vec<PathBuf>,
    /// 윈도우의 PATHEXT(`.exe` 꼴). 그 밖에는 비어 있다
    pub pathext: Vec<String>,
    /// `KKAEBI_SETUP`
    pub setup_env: Option<PathBuf>,
    /// 지금 실행 파일이 있는 폴더
    pub exe_dir: Option<PathBuf>,
}

pub struct ToolStatus {
    pub id: &'static str,
    pub summary: &'static str,
    pub homepage: &'static str,
    pub installed: bool,
    pub path: Option<PathBuf>,
    pub install: Option<String>,
    pub rc_line: Option<String>,
    pub rc_done: bool,
}

pub struct Report {
    pub shell: Option<&'static str>,
    pub rc_file: Option<PathBuf>,
    pub rc_display: Option<String>,
    pub setup_command: Option<String>,
    pub tools: Vec<ToolStatus>,
}

/// PATH 다음에 볼 잘 알려진 설치 폴더(#1200). Dock·Finder로 띄운 macOS 앱은 launchd의 PATH
/// (`/usr/bin:/bin:/usr/sbin:/sbin`)만 물려받아, 셸의 `.zprofile`이 더하는 Homebrew 폴더를 모른다.
/// 폴더가 있는지만 보고 아무것도 실행하지 않는다(셸을 띄워 PATH를 물으면 사용자 시작 파일이 돈다)
pub fn well_known_dirs(os: Os, home: Option<&Path>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    match os {
        Os::MacOs => {
            v.push("/opt/homebrew/bin".into());
            v.push("/usr/local/bin".into());
            if let Some(h) = home {
                v.push(h.join(".cargo").join("bin"));
                v.push(h.join(".local").join("bin"));
            }
        }
        Os::Linux => {
            v.push("/home/linuxbrew/.linuxbrew/bin".into());
            v.push("/usr/local/bin".into());
            v.push("/snap/bin".into());
            if let Some(h) = home {
                v.push(h.join(".linuxbrew").join("bin"));
                v.push(h.join(".cargo").join("bin"));
                v.push(h.join(".local").join("bin"));
            }
        }
        Os::Windows => {
            if let Some(h) = home {
                v.push(h.join("scoop").join("shims"));
                let local = h.join("AppData").join("Local").join("Microsoft");
                v.push(local.join("WinGet").join("Links"));
                v.push(local.join("WindowsApps"));
            }
        }
    }
    v
}

impl Env {
    /// 찾을 폴더: PATH 다음에 잘 알려진 폴더(이미 PATH에 있으면 빼고)
    pub fn search_dirs(&self) -> Vec<PathBuf> {
        let mut v = self.path.clone();
        for d in &self.extra {
            if !v.contains(d) {
                v.push(d.clone());
            }
        }
        v
    }

    /// 지금 프로세스의 환경에서 읽는다. `KKAEBI_TOOLS_PATH`가 있으면 PATH 대신 그 값만 쓴다(시험용)
    pub fn from_process() -> Env {
        let os = Os::current();
        let tools_path = std::env::var_os("KKAEBI_TOOLS_PATH");
        let fixed = tools_path.is_some();
        let path_var = tools_path.or_else(|| std::env::var_os("PATH"));
        let path = path_var
            .map(|v| {
                std::env::split_paths(&v)
                    .filter(|p| !p.as_os_str().is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let pathext = if os == Os::Windows {
            std::env::var("PATHEXT")
                .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into())
                .split(';')
                .filter(|e| !e.is_empty())
                .map(str::to_string)
                .collect()
        } else {
            Vec::new()
        };
        let home = std::env::var_os("HOME")
            .or_else(|| {
                if os == Os::Windows {
                    std::env::var_os("USERPROFILE")
                } else {
                    None
                }
            })
            .filter(|h| !h.is_empty())
            .map(PathBuf::from);
        let extra = if fixed {
            Vec::new()
        } else {
            well_known_dirs(os, home.as_deref())
        };
        Env {
            os,
            home,
            shell: std::env::var("SHELL").ok(),
            zdotdir: std::env::var_os("ZDOTDIR").map(PathBuf::from),
            path,
            extra,
            pathext,
            setup_env: std::env::var_os("KKAEBI_SETUP")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
            exe_dir: std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_path_buf)),
        }
    }
}

/// `$SHELL` 값의 파일 이름으로 셸을 정한다(zsh, bash, fish 말고는 None)
pub fn shell_name(shell: Option<&str>) -> Option<&'static str> {
    let s = shell?;
    let base = s.rsplit(['/', '\\']).next().unwrap_or(s);
    let base = base.strip_suffix(".exe").unwrap_or(base);
    match base {
        "zsh" => Some("zsh"),
        "bash" => Some("bash"),
        "fish" => Some("fish"),
        _ => None,
    }
}

/// 셸 설정 파일 경로. zsh는 `ZDOTDIR`이 비어 있지 않으면 거기의 `.zshrc`
pub fn rc_file(shell: &str, home: Option<&Path>, zdotdir: Option<&Path>) -> Option<PathBuf> {
    match shell {
        "zsh" => match zdotdir.filter(|z| !z.as_os_str().is_empty()) {
            Some(z) => Some(z.join(".zshrc")),
            None => home.map(|h| h.join(".zshrc")),
        },
        "bash" => home.map(bash_rc_file),
        "fish" => home.map(|h| h.join(".config").join("fish").join("config.fish")),
        _ => None,
    }
}

/// bash에 줄을 걸 파일(#1208). 깨비의 bash 탭은 로그인 셸처럼 시작해(셸 통합의 `BT_BASH_LOGIN`, 통합을 끄면
/// `bash -l`) `.bash_profile` → `.bash_login` → `.profile` 중 처음 있는 것만 읽고, `.bashrc`는 그 파일이 읽어 줄 때만 읽힌다.
/// - 그 파일이 `.bashrc`를 읽으면 `.bashrc`(다른 터미널의 대화형 bash도 읽는다)
/// - 아니면 그 파일. 단 `.profile`은 sh도 읽어 bash 줄을 두지 않고 `.bash_profile`을 새로 쓴다
///   (그러면 `.profile`이 가려지므로 `kkaebi-setup`이 `.profile`을 읽는 줄을 먼저 넣는다)
/// - 하나도 없으면 `.bash_profile`
///
/// 파일을 읽기만 하고 아무것도 실행하지 않는다
fn bash_rc_file(home: &Path) -> PathBuf {
    let login = [".bash_profile", ".bash_login", ".profile"]
        .iter()
        .map(|n| home.join(n))
        .find(|p| p.is_file());
    let Some(login) = login else {
        return home.join(".bash_profile");
    };
    let text = std::fs::read_to_string(&login).unwrap_or_default();
    let reads_bashrc = text.lines().any(|l| {
        let l = l.trim_start();
        !l.starts_with('#') && l.contains(".bashrc")
    });
    if reads_bashrc {
        home.join(".bashrc")
    } else if login.file_name().is_some_and(|n| n == ".profile") {
        home.join(".bash_profile")
    } else {
        login
    }
}

/// 사람에게 보일 표기: 홈 밑이면 `~/...`
pub fn tilde(p: &Path, home: Option<&Path>) -> String {
    if let Some(rel) = home.and_then(|h| p.strip_prefix(h).ok()) {
        let rel = rel.to_string_lossy().replace('\\', "/");
        return format!("~/{rel}");
    }
    p.to_string_lossy().into_owned()
}

/// 실행 권한이 있는 일반 파일인가(링크는 따라간다). 아무것도 실행하지 않는다
fn is_exec_file(p: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(p) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// 폴더들을 차례로 보며 `name`(윈도우는 PATHEXT를 붙여)의 실행 파일을 찾는다
pub fn find_exe(dirs: &[PathBuf], name: &str, pathext: &[String]) -> Option<PathBuf> {
    for d in dirs {
        if d.as_os_str().is_empty() {
            continue;
        }
        if pathext.is_empty() {
            let c = d.join(name);
            if is_exec_file(&c) {
                return Some(c);
            }
        } else {
            for e in pathext {
                let c = d.join(format!("{name}{e}"));
                if is_exec_file(&c) {
                    return Some(c);
                }
            }
        }
    }
    None
}

/// 설치 명령: 운영체제 순서대로 PATH에 있는 관리자를 보고, 그 관리자에 이 도구의 줄이 있으면 쓴다.
/// 줄이 없으면 다음 관리자로 넘어간다
pub fn install_command(
    os: Os,
    dirs: &[PathBuf],
    pathext: &[String],
    table: &[(&str, &str, &str)],
    id: &str,
) -> Option<String> {
    managers(os).iter().find_map(|m| {
        find_exe(dirs, m, pathext)?;
        table
            .iter()
            .find(|(tm, tid, _)| tm == m && *tid == id)
            .map(|(_, _, cmd)| (*cmd).to_string())
    })
}

/// 셸에 그대로 넣을 수 있게 작은따옴표로 감싼다(안의 작은따옴표는 `'"'"'`)
pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}

/// `kkaebi-setup` 찾기: 환경 변수 → 실행 파일 옆 → `../Resources` → PATH
pub fn find_setup(env: Option<&Path>, exe_dir: Option<&Path>, dirs: &[PathBuf], pathext: &[String]) -> Option<PathBuf> {
    if let Some(p) = env {
        return is_exec_file(p).then(|| p.to_path_buf());
    }
    if let Some(d) = exe_dir {
        let beside = d.join("kkaebi-setup");
        if is_exec_file(&beside) {
            return Some(beside);
        }
        let res = d.join("..").join("Resources").join("kkaebi-setup");
        if is_exec_file(&res) {
            return Some(res);
        }
    }
    find_exe(dirs, "kkaebi-setup", pathext)
}

/// 환경을 읽어 도구마다 상태를 모은다. `table`은 `(관리자, id, 명령)` 표(시험은 가짜 표를 넘긴다)
pub fn report(env: &Env, table: &[(&str, &str, &str)]) -> Report {
    let shell = shell_name(env.shell.as_deref());
    let rc = shell.and_then(|s| rc_file(s, env.home.as_deref(), env.zdotdir.as_deref()));
    let rc_text = rc.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
    let dirs = env.search_dirs();
    let setup_command = find_setup(env.setup_env.as_deref(), env.exe_dir.as_deref(), &dirs, &env.pathext)
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|s| !s.chars().any(char::is_control))
        .map(|s| shell_quote(&s));
    let tools = TOOLS
        .iter()
        .map(|t| {
            let path = find_exe(&dirs, t.bin, &env.pathext);
            let rc_line = shell
                .and_then(|s| t.rc.iter().find(|(sh, _)| *sh == s))
                .map(|(_, l)| (*l).to_string());
            let rc_done = match (&rc_line, &rc_text) {
                (Some(l), Some(text)) => text.lines().any(|x| x == l),
                _ => false,
            };
            ToolStatus {
                id: t.id,
                summary: t.summary,
                homepage: t.homepage,
                installed: path.is_some(),
                path,
                install: install_command(env.os, &dirs, &env.pathext, table, t.id),
                rc_line,
                rc_done,
            }
        })
        .collect();
    Report {
        shell,
        rc_display: rc.as_ref().map(|p| tilde(p, env.home.as_deref())),
        rc_file: rc,
        setup_command,
        tools,
    }
}

impl Report {
    /// 한 줄 JSON(끝에 줄바꿈)
    pub fn to_json(&self, _env: &Env) -> String {
        let tools: Vec<Value> = self
            .tools
            .iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "title": t.id,
                    "summary": t.summary,
                    "homepage": t.homepage,
                    "installed": t.installed,
                    "path": t.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
                    "install": t.install,
                    "rc_line": t.rc_line,
                    "rc_done": t.rc_done,
                })
            })
            .collect();
        let v = json!({
            "version": 1,
            "shell": self.shell,
            "rc_file": self.rc_display,
            "setup_command": self.setup_command,
            "tools": tools,
        });
        format!("{v}\n")
    }

    /// 스크립트용 TSV. 빈 칸은 `-`
    pub fn to_tsv(&self) -> String {
        let dash = |s: Option<&str>| s.filter(|s| !s.is_empty()).unwrap_or("-").to_string();
        let mut out = String::from("#kkaebi-tools 1\n");
        let rc = self.rc_file.as_ref().map(|p| p.to_string_lossy().into_owned());
        out.push_str(&format!("rc\t{}\n", dash(rc.as_deref())));
        for t in &self.tools {
            out.push_str(&format!(
                "tool\t{}\t{}\t{}\t{}\n",
                t.id,
                u8::from(t.installed),
                dash(t.install.as_deref()),
                dash(t.rc_line.as_deref())
            ));
        }
        out
    }

    /// 사람이 읽는 표
    pub fn to_table(&self, _env: &Env) -> String {
        let mut out = String::new();
        out.push_str(&format!("셸: {}\n", self.shell.unwrap_or("알 수 없음")));
        out.push_str(&format!(
            "셸 설정 파일: {}\n\n",
            self.rc_display.as_deref().unwrap_or("-")
        ));
        for t in &self.tools {
            let state = if t.installed { "설치됨" } else { "없음" };
            out.push_str(&format!("{:<9} {}  {}\n", t.id, state, t.summary));
            out.push_str(&format!(
                "          설치 명령: {}\n",
                t.install.as_deref().unwrap_or("-")
            ));
            match &t.rc_line {
                Some(l) => out.push_str(&format!(
                    "          셸에 걸 줄: {}{}\n",
                    l,
                    if t.rc_done { " (이미 있음)" } else { "" }
                )),
                None => out.push_str("          셸에 걸 줄: -\n"),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bt-tools-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn exe(dir: &Path, name: &str) {
        fs::write(dir.join(name), "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    fn env(os: Os, home: &Path, bin: &Path) -> Env {
        Env {
            os,
            home: Some(home.to_path_buf()),
            shell: Some("/bin/zsh".into()),
            zdotdir: None,
            path: vec![bin.to_path_buf()],
            extra: vec![],
            pathext: vec![],
            setup_env: None,
            exe_dir: None,
        }
    }

    /// #1200: Dock으로 띄운 앱의 PATH는 `/usr/bin:/bin:/usr/sbin:/sbin`뿐이라 Homebrew 폴더가 없다.
    /// 잘 알려진 설치 폴더를 PATH 뒤에 더 본다
    #[test]
    fn well_known_dirs_cover_package_manager_bins() {
        let h = Path::new("/Users/u");
        let mac = well_known_dirs(Os::MacOs, Some(h));
        assert!(mac.contains(&PathBuf::from("/opt/homebrew/bin")), "{mac:?}");
        assert!(mac.contains(&PathBuf::from("/usr/local/bin")), "{mac:?}");
        assert!(mac.contains(&h.join(".cargo").join("bin")), "{mac:?}");
        let lin = well_known_dirs(Os::Linux, Some(Path::new("/home/u")));
        assert!(
            lin.contains(&PathBuf::from("/home/linuxbrew/.linuxbrew/bin")),
            "{lin:?}"
        );
        assert!(lin.contains(&PathBuf::from("/home/u/.local/bin")), "{lin:?}");
        let w = Path::new("C:/Users/u");
        let win = well_known_dirs(Os::Windows, Some(w));
        assert!(win.contains(&w.join("scoop").join("shims")), "{win:?}");
        assert!(
            win.contains(&w.join("AppData").join("Local").join("Microsoft").join("WindowsApps")),
            "{win:?}"
        );
        // 홈이 없으면 홈 밑 폴더는 없다
        assert!(
            well_known_dirs(Os::MacOs, None)
                .iter()
                .all(|d| !d.starts_with("/Users"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn extra_dirs_are_searched_after_path() {
        let home = tmp("extra-h");
        let launchd_path = tmp("extra-p"); // /usr/bin 같은 자리, 도구 없음
        let brew_bin = tmp("extra-b"); // /opt/homebrew/bin 같은 자리
        exe(&brew_bin, "brew");
        exe(&brew_bin, "fzf");
        let mut e = env(Os::MacOs, &home, &launchd_path);
        let r = report(&e, INSTALL);
        assert!(!r.tools[1].installed, "더하기 전에는 못 찾는다");
        e.extra = vec![brew_bin.clone()];
        let r = report(&e, INSTALL);
        let fzf = &r.tools[1];
        assert!(fzf.installed);
        assert_eq!(fzf.path.as_deref(), Some(brew_bin.join("fzf").as_path()));
        assert_eq!(r.tools[0].install.as_deref(), Some("brew install starship"));
        // PATH에 있으면 PATH 쪽이 먼저다
        exe(&launchd_path, "fzf");
        let r = report(&e, INSTALL);
        assert_eq!(r.tools[1].path.as_deref(), Some(launchd_path.join("fzf").as_path()));
    }

    #[test]
    fn shell_is_picked_from_the_file_name() {
        assert_eq!(shell_name(Some("/bin/zsh")), Some("zsh"));
        assert_eq!(shell_name(Some("/usr/local/bin/bash")), Some("bash"));
        assert_eq!(shell_name(Some("/opt/homebrew/bin/fish")), Some("fish"));
        assert_eq!(shell_name(Some("C:\\tools\\bash.exe")), Some("bash"));
        assert_eq!(shell_name(Some("/bin/sh")), None);
        assert_eq!(shell_name(Some("")), None);
        assert_eq!(shell_name(None), None);
    }

    #[test]
    fn rc_file_per_shell_and_zdotdir() {
        let h = Path::new("/home/u");
        assert_eq!(rc_file("zsh", Some(h), None), Some(h.join(".zshrc")));
        assert_eq!(
            rc_file("zsh", Some(h), Some(Path::new("/z"))),
            Some(PathBuf::from("/z/.zshrc"))
        );
        assert_eq!(rc_file("zsh", Some(h), Some(Path::new(""))), Some(h.join(".zshrc")));
        // 로그인 파일이 하나도 없는 홈: bash 탭이 읽을 .bash_profile(#1208)
        assert_eq!(rc_file("bash", Some(h), None), Some(h.join(".bash_profile")));
        assert_eq!(
            rc_file("fish", Some(h), None),
            Some(h.join(".config").join("fish").join("config.fish"))
        );
        assert_eq!(rc_file("bash", None, None), None);
        assert_eq!(tilde(&h.join(".zshrc"), Some(h)), "~/.zshrc");
        assert_eq!(tilde(Path::new("/z/.zshrc"), Some(h)), "/z/.zshrc");
    }

    /// #1208: 깨비의 bash 탭은 로그인 셸이라 .bash_profile → .bash_login → .profile 중 처음 있는 것만 읽는다
    #[test]
    fn bash_rc_is_the_file_a_login_bash_reads() {
        let h = tmp("bashrc");
        let bash = |files: &[(&str, &str)]| {
            for n in [".bash_profile", ".bash_login", ".profile", ".bashrc"] {
                let _ = fs::remove_file(h.join(n));
            }
            for (n, body) in files {
                fs::write(h.join(n), body).unwrap();
            }
            rc_file("bash", Some(&h), None).unwrap()
        };
        // .bashrc뿐: 로그인 bash는 .bashrc를 읽지 않는다
        assert_eq!(bash(&[(".bashrc", "x=1\n")]), h.join(".bash_profile"));
        // .bash_profile이 .bashrc를 읽으면 .bashrc
        assert_eq!(
            bash(&[(".bash_profile", "[ -f ~/.bashrc ] && . ~/.bashrc\n"), (".bashrc", "")]),
            h.join(".bashrc")
        );
        assert_eq!(
            bash(&[(".bash_profile", "source \"$HOME/.bashrc\"\n")]),
            h.join(".bashrc")
        );
        // 읽지 않으면 .bash_profile
        assert_eq!(
            bash(&[(".bash_profile", "export A=1\n"), (".bashrc", "")]),
            h.join(".bash_profile")
        );
        // 주석 속 .bashrc는 읽는 것이 아니다
        assert_eq!(bash(&[(".bash_profile", "# . ~/.bashrc\n")]), h.join(".bash_profile"));
        // .bash_login
        assert_eq!(bash(&[(".bash_login", "export A=1\n")]), h.join(".bash_login"));
        // .bash_profile이 있으면 .bash_login·.profile은 읽지 않는다
        assert_eq!(
            bash(&[(".bash_profile", "export A=1\n"), (".profile", ". ~/.bashrc\n")]),
            h.join(".bash_profile")
        );
        // .profile(Ubuntu 기본 파일처럼 .bashrc를 읽음)이면 .bashrc
        assert_eq!(
            bash(&[(
                ".profile",
                "if [ -n \"$BASH_VERSION\" ]; then\n  . \"$HOME/.bashrc\"\nfi\n"
            )]),
            h.join(".bashrc")
        );
        // .profile이 .bashrc를 읽지 않으면 .profile에는 넣지 않는다(sh도 읽는 파일). .bash_profile을 새로 쓴다
        assert_eq!(bash(&[(".profile", "export A=1\n")]), h.join(".bash_profile"));
    }

    #[test]
    fn installed_means_executable_regular_file_on_path() {
        let bin = tmp("inst");
        exe(&bin, "fzf");
        fs::create_dir(bin.join("btop")).unwrap();
        #[cfg(unix)]
        {
            fs::write(bin.join("yazi"), "x").unwrap(); // 실행 권한 없음
        }
        let dirs = vec![PathBuf::new(), bin.clone()];
        assert_eq!(find_exe(&dirs, "fzf", &[]), Some(bin.join("fzf")));
        assert_eq!(find_exe(&dirs, "btop", &[]), None);
        #[cfg(unix)]
        assert_eq!(find_exe(&dirs, "yazi", &[]), None);
        assert_eq!(find_exe(&dirs, "lazygit", &[]), None);
    }

    #[test]
    fn pathext_is_appended_when_given() {
        let bin = tmp("ext");
        exe(&bin, "fzf.exe");
        let dirs = vec![bin.clone()];
        assert_eq!(find_exe(&dirs, "fzf", &[".exe".into()]), Some(bin.join("fzf.exe")));
        assert_eq!(find_exe(&dirs, "fzf", &[]), None);
    }

    const FAKE: &[(&str, &str, &str)] = &[
        ("apt", "fzf", "sudo apt install fzf"),
        ("brew", "fzf", "brew install fzf"),
        ("brew", "btop", "brew install btop"),
        ("scoop", "btop", "scoop install btop"),
    ];

    #[test]
    fn manager_order_and_fall_through() {
        let bin = tmp("mgr");
        let dirs = vec![bin.clone()];
        // 관리자가 하나도 없으면 명령 없음
        assert_eq!(install_command(Os::Linux, &dirs, &[], FAKE, "fzf"), None);
        exe(&bin, "brew");
        assert_eq!(
            install_command(Os::Linux, &dirs, &[], FAKE, "fzf").as_deref(),
            Some("brew install fzf")
        );
        // apt가 brew보다 앞
        exe(&bin, "apt");
        assert_eq!(
            install_command(Os::Linux, &dirs, &[], FAKE, "fzf").as_deref(),
            Some("sudo apt install fzf")
        );
        // apt에 btop 줄이 없으면 brew로 넘어간다
        assert_eq!(
            install_command(Os::Linux, &dirs, &[], FAKE, "btop").as_deref(),
            Some("brew install btop")
        );
        // pacman이 PATH에 있어도 줄이 없으면 건너뛴다
        exe(&bin, "pacman");
        assert_eq!(
            install_command(Os::Linux, &dirs, &[], FAKE, "fzf").as_deref(),
            Some("sudo apt install fzf")
        );
        // macOS는 brew만 본다
        assert_eq!(
            install_command(Os::MacOs, &dirs, &[], FAKE, "fzf").as_deref(),
            Some("brew install fzf")
        );
        // 어느 관리자에도 줄이 없는 도구
        assert_eq!(install_command(Os::Linux, &dirs, &[], FAKE, "yazi"), None);
        // 윈도우는 scoop → winget
        assert_eq!(install_command(Os::Windows, &dirs, &[], FAKE, "btop"), None);
        exe(&bin, "scoop");
        assert_eq!(
            install_command(Os::Windows, &dirs, &[], FAKE, "btop").as_deref(),
            Some("scoop install btop")
        );
    }

    #[test]
    fn real_table_has_brew_for_all_five() {
        for t in TOOLS {
            assert!(INSTALL.iter().any(|(m, id, _)| *m == "brew" && *id == t.id), "{}", t.id);
        }
        assert_eq!(TOOLS.len(), 5);
    }

    /// 확인하지 못했거나 다른 프로젝트인 쌍은 표에 없어야 한다
    #[test]
    fn real_table_leaves_out_unverified_pairs() {
        let has = |m: &str, id: &str| INSTALL.iter().any(|(a, b, _)| *a == m && *b == id);
        for (m, id) in [
            ("apt", "starship"),
            ("apt", "lazygit"),
            ("apt", "yazi"),
            ("dnf", "starship"),
            ("dnf", "yazi"),
            ("scoop", "lazygit"),
            ("scoop", "btop"),
            ("winget", "btop"),
        ] {
            assert!(!has(m, id), "{m} {id}");
        }
        // 표의 관리자 이름과 도구 id는 아는 것뿐이다
        for (m, id, _) in INSTALL {
            assert!(["brew", "pacman", "apt", "dnf", "scoop", "winget"].contains(m), "{m}");
            assert!(TOOLS.iter().any(|t| t.id == *id), "{id}");
        }
    }

    #[test]
    fn rc_done_reads_the_rc_file() {
        let home = tmp("rc");
        let bin = tmp("rcbin");
        exe(&bin, "brew");
        exe(&bin, "starship");
        let e = env(Os::MacOs, &home, &bin);
        let r = report(&e, INSTALL);
        let s = r.tools.iter().find(|t| t.id == "starship").unwrap();
        assert!(s.installed);
        assert_eq!(s.rc_line.as_deref(), Some("eval \"$(starship init zsh)\""));
        assert!(!s.rc_done, "파일이 없으면 false");
        fs::write(
            home.join(".zshrc"),
            "alias a=b\neval \"$(starship init zsh)\"\r\n# source <(fzf --zsh)\n",
        )
        .unwrap();
        let r = report(&e, INSTALL);
        assert!(r.tools.iter().find(|t| t.id == "starship").unwrap().rc_done);
        // 주석 처리된 줄은 한 줄로 치지 않는다
        assert!(!r.tools.iter().find(|t| t.id == "fzf").unwrap().rc_done);
        let lg = r.tools.iter().find(|t| t.id == "lazygit").unwrap();
        assert_eq!(lg.rc_line, None);
        assert!(!lg.rc_done);
    }

    #[test]
    fn unknown_shell_has_no_rc_lines() {
        let home = tmp("sh");
        let bin = tmp("shbin");
        let mut e = env(Os::MacOs, &home, &bin);
        e.shell = Some("/bin/sh".into());
        let r = report(&e, INSTALL);
        assert_eq!(r.shell, None);
        assert_eq!(r.rc_display, None);
        assert!(r.tools.iter().all(|t| t.rc_line.is_none() && !t.rc_done));
    }

    #[test]
    fn setup_command_quotes_single_quotes() {
        assert_eq!(shell_quote("/a b/kkaebi-setup"), "'/a b/kkaebi-setup'");
        assert_eq!(shell_quote("/it's/x"), "'/it'\"'\"'s/x'");
    }

    #[test]
    fn setup_lookup_order() {
        let a = tmp("sa");
        let macos = a.join("MacOS");
        let res = a.join("Resources");
        fs::create_dir_all(&macos).unwrap();
        fs::create_dir_all(&res).unwrap();
        let pathdir = tmp("sp");
        exe(&pathdir, "kkaebi-setup");
        let dirs = vec![pathdir.clone()];
        // PATH만
        assert_eq!(
            find_setup(None, Some(&macos), &dirs, &[]),
            Some(pathdir.join("kkaebi-setup"))
        );
        // Resources가 PATH보다 앞
        exe(&res, "kkaebi-setup");
        assert_eq!(
            find_setup(None, Some(&macos), &dirs, &[]),
            Some(macos.join("..").join("Resources").join("kkaebi-setup"))
        );
        // 실행 파일 옆이 더 앞
        exe(&macos, "kkaebi-setup");
        assert_eq!(
            find_setup(None, Some(&macos), &dirs, &[]),
            Some(macos.join("kkaebi-setup"))
        );
        // 환경 변수가 맨 앞
        let forced = pathdir.join("kkaebi-setup");
        assert_eq!(
            find_setup(Some(&forced), Some(&macos), &dirs, &[]),
            Some(forced.clone())
        );
        // 없으면 None
        assert_eq!(find_setup(None, None, &[], &[]), None);
    }

    #[cfg(unix)]
    #[test]
    fn setup_path_with_control_chars_is_dropped() {
        let home = tmp("cc-h");
        let bin = tmp("cc-b");
        let evil = tmp("cc-e").join("a\nb");
        fs::create_dir_all(&evil).unwrap();
        exe(&evil, "kkaebi-setup");
        let mut e = env(Os::MacOs, &home, &bin);
        e.setup_env = Some(evil.join("kkaebi-setup"));
        assert_eq!(report(&e, INSTALL).setup_command, None);
    }

    fn fixture(tag: &str) -> (Env, PathBuf) {
        let home = tmp(&format!("{tag}-h"));
        let bin = tmp(&format!("{tag}-b"));
        exe(&bin, "brew");
        exe(&bin, "fzf");
        let setup = tmp(&format!("{tag}-s"));
        exe(&setup, "kkaebi-setup");
        let mut e = env(Os::MacOs, &home, &bin);
        e.setup_env = Some(setup.join("kkaebi-setup"));
        (e, home)
    }

    #[test]
    fn json_shape() {
        let (e, _) = fixture("json");
        let r = report(&e, INSTALL);
        let text = r.to_json(&e);
        assert_eq!(text.lines().count(), 1);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["version"], 1);
        assert_eq!(v["shell"], "zsh");
        assert_eq!(v["rc_file"], "~/.zshrc");
        assert!(v["setup_command"].as_str().unwrap().starts_with('\''));
        let tools = v["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 5);
        let fzf = tools.iter().find(|t| t["id"] == "fzf").unwrap();
        assert_eq!(fzf["installed"], true);
        assert!(fzf["path"].as_str().unwrap().ends_with("fzf"));
        assert_eq!(fzf["install"], "brew install fzf");
        assert_eq!(fzf["rc_line"], "source <(fzf --zsh)");
        assert_eq!(fzf["rc_done"], false);
        let st = tools.iter().find(|t| t["id"] == "starship").unwrap();
        assert_eq!(st["installed"], false);
        assert!(st["path"].is_null());
        assert!(tools.iter().find(|t| t["id"] == "btop").unwrap()["rc_line"].is_null());
    }

    #[test]
    fn json_null_setup_and_shell() {
        let home = tmp("nj");
        let bin = tmp("njbin");
        let mut e = env(Os::Linux, &home, &bin);
        e.shell = None;
        let v: serde_json::Value = serde_json::from_str(&report(&e, INSTALL).to_json(&e)).unwrap();
        assert!(v["shell"].is_null());
        assert!(v["rc_file"].is_null());
        assert!(v["setup_command"].is_null());
        assert!(v["tools"][0]["install"].is_null());
    }

    #[test]
    fn tsv_shape_and_no_control_chars() {
        let (e, home) = fixture("tsv");
        let r = report(&e, INSTALL);
        let t = r.to_tsv();
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(lines[0], "#kkaebi-tools 1");
        assert_eq!(lines[1], format!("rc\t{}", home.join(".zshrc").display()));
        assert_eq!(lines.len(), 2 + 5);
        for l in &lines[2..] {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "{l}");
            assert_eq!(f[0], "tool");
            assert!(f.iter().all(|x| !x.is_empty()));
        }
        assert!(lines.contains(&"tool\tfzf\t1\tbrew install fzf\tsource <(fzf --zsh)"));
        assert!(lines.contains(&"tool\tbtop\t0\tbrew install btop\t-"));
        // 명령도 걸 줄도 탭·줄바꿈 말고는 제어 문자가 없다
        for tool in TOOLS {
            for (_, line) in tool.rc {
                assert!(!line.chars().any(char::is_control), "{line}");
            }
        }
        for (_, _, cmd) in INSTALL {
            assert!(!cmd.chars().any(char::is_control), "{cmd}");
        }
    }

    #[test]
    fn tsv_without_rc_file_uses_dash() {
        let home = tmp("tn");
        let bin = tmp("tnbin");
        let mut e = env(Os::MacOs, &home, &bin);
        e.shell = None;
        let t = report(&e, INSTALL).to_tsv();
        assert_eq!(t.lines().nth(1), Some("rc\t-"));
    }

    #[test]
    fn table_lists_every_tool() {
        let (e, _) = fixture("table");
        let t = report(&e, INSTALL).to_table(&e);
        for tool in TOOLS {
            assert!(t.contains(tool.id), "{t}");
        }
        assert!(t.contains("brew install fzf"));
        assert!(!t.contains("ADR"));
    }
}
