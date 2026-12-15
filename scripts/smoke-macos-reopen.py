#!/usr/bin/env python3
# macOS 데스크톱 세션에서 실행한다. 먼저 cargo build -p bt-app -p bt-ctl로 빌드한다.
# 사용: python3 scripts/smoke-macos-reopen.py [kkaebi 실행 파일] [btctl 실행 파일]
import json
import os
import pathlib
import plistlib
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time

repo = pathlib.Path(__file__).resolve().parents[1]
binary = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else repo / "target/debug/kkaebi").resolve()
btctl = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else repo / "target/debug/btctl").resolve()


def wait_for(description, check, seconds=8):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        result = check()
        if result:
            return result
        time.sleep(0.15)
    raise AssertionError(f"{description}: 시간 초과")


with tempfile.TemporaryDirectory(prefix="kk1188-", dir="/tmp") as temp:
    root = pathlib.Path(temp)
    app = root / "Kkaebi Reopen Test.app"
    macos = app / "Contents/MacOS"
    macos.mkdir(parents=True)
    fixture = macos / "kkaebi"
    shutil.copy2(binary, fixture)
    bundle_id = "local.kkaebi.reopen." + root.name.replace("-", "")
    with (app / "Contents/Info.plist").open("wb") as plist:
        plistlib.dump({
            "CFBundleExecutable": "kkaebi",
            "CFBundleIdentifier": bundle_id,
            "CFBundleName": "Kkaebi Reopen Test",
            "CFBundlePackageType": "APPL",
        }, plist)
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", app], check=True)

    def running_pid():
        info = subprocess.run(["/usr/bin/lsappinfo", "info", "-only", "pid", bundle_id],
                              capture_output=True, text=True)
        found = re.search(r'"pid"=(\d+)', info.stdout)
        return int(found[1]) if found else None

    def ctl(*args):
        env = dict(os.environ, BT_SOCKET=str(socket_dir / f"{pid}.sock"))
        return subprocess.run([btctl, *args], env=env, capture_output=True, text=True)

    def tabs():
        response = ctl("list", "--json")
        return json.loads(response.stdout) if response.returncode == 0 else None

    def reopen():
        subprocess.run(["/usr/bin/open", "-a", app], check=True)

    socket_dir = root / f"kkaebi-{os.getuid()}"
    log_path = root / "app.log"
    config = ["--config-default-files=false", "--auto-update=off", "--window-save-state=never",
              "--shell-integration=none", "--command=/bin/sh", "--confirm-close-surface=false"]
    env = dict(os.environ, HOME=temp, XDG_RUNTIME_DIR=temp)
    with log_path.open("wb") as log:
        proc = subprocess.Popen([fixture, *config], env=env, stdout=log, stderr=log)
        pid = proc.pid
        try:
            wait_for("초기 터미널 칸 1개", lambda: len(tabs() or []) == 1)
            assert running_pid() == proc.pid, "시험 앱이 LaunchServices에 등록되지 않음"
            assert ctl("close").returncode == 0
            wait_for("마지막 칸 닫힘", lambda: tabs() == [])
            assert proc.poll() is None, "기본값인데 앱이 종료됨"
            reopen()
            try:
                wait_for("Dock과 같은 LaunchServices 재열기 후 새 칸 1개", lambda: len(tabs() or []) == 1, 4)
            except AssertionError as error:
                observed = tabs()
                count = len(observed) if observed is not None else "제어 소켓 응답 없음"
                raise AssertionError(f"{error}. 재열기 후 터미널 칸 수 {count}") from None
            assert running_pid() == proc.pid, "재열기는 같은 프로세스에서 처리해야 함"
            reopen()
            reopen()
            time.sleep(0.6)
            assert len(tabs() or []) == 1, "열린 창이 있는데 중복 생성됨"
            print("기존 프로세스에서 0개 → 1개, 두 번 더 재열기 후 1개")

            assert ctl("send-key", "--mods", "command", "q").returncode == 0
            assert proc.wait(timeout=8) == 0, "⌘Q가 앱을 정상 종료하지 못함"
            wait_for("⌘Q 뒤 LaunchServices에서 사라짐", lambda: running_pid() is None)
            subprocess.run([
                "/usr/bin/open", "-a", app,
                "--env", f"HOME={temp}", "--env", f"XDG_RUNTIME_DIR={temp}",
                "--stderr", str(log_path),
                "--args", *config, "--quit-after-last-window-closed=true",
            ], check=True)
            pid = wait_for("종료 뒤 재실행한 앱 등록", running_pid)
            assert pid != proc.pid, "종료 뒤 새 프로세스가 필요함"
            wait_for("종료 뒤 재실행한 앱의 터미널 칸 1개", lambda: len(tabs() or []) == 1)
            assert ctl("close").returncode == 0
            wait_for("마지막 창을 닫으면 앱도 종료", lambda: running_pid() is None)
            print("⌘Q로 종료 → 새 프로세스에서 1개 → 마지막 창을 닫으면 종료")
        except Exception:
            print(log_path.read_text(errors="replace"), file=sys.stderr)
            raise
        finally:
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
            # LaunchServices가 띄운 시험 앱도 실패 시 정리한다.
            remaining = running_pid()
            if remaining is not None and remaining != proc.pid:
                os.kill(remaining, signal.SIGTERM)
