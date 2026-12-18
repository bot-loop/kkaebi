#!/bin/sh
# assets/kkaebi-setup 시험. 가짜 kkaebi(+tools --tsv를 찍는 sh 스크립트)와 임시 HOME만 쓰고,
# 실제 패키지 관리자·사용자의 rc 파일은 건드리지 않는다.
#   scripts/test-kkaebi-setup.sh              sh로 돌린다
#   KK_TEST_SH=dash dash scripts/test-kkaebi-setup.sh   dash로 돌린다
set -u

ROOT=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
SETUP=$ROOT/assets/kkaebi-setup
SUT_SH=${KK_TEST_SH:-sh}

BASE=${KK_TEST_TMP:-${TMPDIR:-/tmp}}
W=$(mktemp -d "${BASE%/}/kkaebi-setup-test.XXXXXX") || exit 1
case $W in
  "${BASE%/}"/kkaebi-setup-test.*) ;;
  *) echo "임시 폴더 경로가 이상합니다: $W" >&2; exit 1 ;;
esac
trap 'rm -rf "$W"' EXIT INT TERM

FAILS=0
PASSES=0
ok() { PASSES=$((PASSES + 1)); }
bad() { FAILS=$((FAILS + 1)); printf '실패: %s\n' "$1"; }
check() { # 설명 명령...
  desc=$1; shift
  if "$@"; then ok; else bad "$desc"; fi
}
has() { grep -Fq -e "$2" "$1"; }          # 파일 글자
lacks() { [ ! -e "$1" ] || ! grep -Fq -e "$2" "$1"; }  # 파일이 없거나 그 글자가 없음
nothing_done() { [ -z "$(ls "$W/marks")" ] && [ ! -e "$RC" ]; }
count() { grep -Fxc -e "$2" "$1"; }       # 파일에서 줄이 몇 번 나오나
ncopies() { n=0; for f in "$1".kkaebi-backup-*; do [ -e "$f" ] && n=$((n + 1)); done; echo "$n"; }

HOME_DIR=$W/home
mkdir -p "$HOME_DIR" "$W/bin" "$W/marks"
RC=$HOME_DIR/.zshrc
FAKE_TSV=$W/tools.tsv

# 가짜 kkaebi: +tools --tsv면 정해 둔 TSV 파일을 그대로 찍는다
cat > "$W/bin/kkaebi" <<FAKE
#!/bin/sh
if [ "\$1" = "+tools" ] && [ "\$2" = "--tsv" ]; then cat "$FAKE_TSV"; exit 0; fi
exit 2
FAKE
chmod 755 "$W/bin/kkaebi"

# 걸 줄 확인(#1204)이 이 컴퓨터에 깔린 도구에 기대지 않게, 잘 도는 가짜 starship·fzf를 PATH 앞에 둔다
mkdir -p "$W/goodbin"
for b in starship fzf; do printf '#!/bin/sh\necho "# %s $*"\n' "$b" > "$W/goodbin/$b"; chmod 755 "$W/goodbin/$b"; done

# shellcheck disable=SC2016  # 글자 그대로 넣는 줄이므로 평가하지 않는다
STARSHIP_LINE='eval "$(starship init zsh)"'
FZF_LINE='source <(fzf --zsh)'

# 표 만들기: 시작 줄, rc 줄, 도구 줄들
write_tsv() { # rc경로 도구줄...
  {
    printf '#kkaebi-tools 1\n'
    printf 'rc\t%s\n' "$1"; shift
    for t in "$@"; do printf '%s\n' "$t"; done
  } > "$FAKE_TSV"
}
tool() { printf 'tool\t%s\t%s\t%s\t%s' "$1" "$2" "$3" "$4"; }  # id 설치0|1 명령 걸줄

reset_env() {
  rm -rf "$HOME_DIR" "$W/marks"
  mkdir -p "$HOME_DIR" "$W/marks"
}

# 사용법: run_setup <표준 입력 파일|-> 인자...  결과는 $W/out, 종료 코드는 $RC_CODE
run_setup() {
  in=$1; shift
  [ "$in" = - ] && in=/dev/null
  env HOME="$HOME_DIR" ZDOTDIR="$HOME_DIR" KKAEBI_BIN="$W/bin/kkaebi" PATH="${TOOLBIN:-$W/goodbin}:$PATH" \
    "$SUT_SH" "$SETUP" "$@" < "$in" > "$W/out" 2>&1
  RC_CODE=$?
}

standard_tsv() {
  write_tsv "$RC" \
    "$(tool starship 0 "printf x > '$W/marks/starship'" "$STARSHIP_LINE")" \
    "$(tool fzf 1 "printf x > '$W/marks/fzf'" "$FZF_LINE")" \
    "$(tool lazygit 0 "printf x > '$W/marks/lazygit'" -)"
}

[ -f "$SETUP" ] || { echo "kkaebi-setup이 없습니다: $SETUP" >&2; exit 1; }

# --- --dry-run: 아무것도 쓰지 않는다
reset_env; standard_tsv
printf 'export A=1\n' > "$RC"; cp "$RC" "$W/rc.orig"
run_setup - --dry-run
check "dry-run 종료 코드 0" [ "$RC_CODE" = 0 ]
check "dry-run은 표지 파일을 만들지 않음" [ -z "$(ls "$W/marks")" ]
check "dry-run은 rc를 바꾸지 않음" cmp -s "$RC" "$W/rc.orig"
check "dry-run은 사본을 만들지 않음" [ "$(ncopies "$RC")" = 0 ]
# --yes와 함께여도 dry-run이 이긴다
run_setup - --dry-run --yes
check "dry-run --yes: 표지 파일 없음" [ -z "$(ls "$W/marks")" ]
check "dry-run --yes: rc 그대로" cmp -s "$RC" "$W/rc.orig"
check "dry-run --yes: 사본 없음" [ "$(ncopies "$RC")" = 0 ]

# --- --yes: 안 깔린 것만 돌고 깔린 것은 건너뜀
reset_env; standard_tsv
run_setup - --yes
check "yes 종료 코드 0" [ "$RC_CODE" = 0 ]
check "yes: starship 설치 명령이 돎" [ -f "$W/marks/starship" ]
check "yes: lazygit 설치 명령이 돎" [ -f "$W/marks/lazygit" ]
check "yes: 이미 깔린 fzf는 건너뜀" [ ! -e "$W/marks/fzf" ]

# --- 표준 입력이 터미널이 아니고 --yes가 없으면 아무것도 깔지 않음
reset_env; standard_tsv
printf 'y\ny\n' > "$W/yes.in"
run_setup "$W/yes.in"
check "입력이 터미널이 아니면 깔지 않음(표지 없음)" [ -z "$(ls "$W/marks")" ]
check "입력이 터미널이 아니어도 오류는 아님" [ "$RC_CODE" = 0 ]
check "입력이 터미널이 아니면 rc도 만들지 않음(깔린 fzf의 줄을 묻지 않고 더하지 않음)" [ ! -e "$RC" ]
check "입력이 터미널이 아니면 사본도 없음" [ "$(ncopies "$RC")" = 0 ]

# --- rc 줄: 처음에는 사본과 주석과 줄
reset_env; standard_tsv
printf 'export A=1' > "$RC"   # 끝 줄바꿈 없음
run_setup - --yes
check "rc에 starship 줄이 한 번" [ "$(count "$RC" "$STARSHIP_LINE")" = 1 ]
check "rc에 주석이 있음" [ "$(count "$RC" '# kkaebi-setup: starship')" = 1 ]
check "rc 원래 내용이 이어 붙은 줄 앞에 그대로" [ "$(head -n 1 "$RC")" = 'export A=1' ]
check "rc에 fzf 줄도(원래 깔려 있어도)" [ "$(count "$RC" "$FZF_LINE")" = 1 ]
check "걸 줄이 없는 lazygit은 줄이 없음" lacks "$RC" lazygit
check "사본이 하나" [ "$(ncopies "$RC")" = 1 ]
for f in "$RC".kkaebi-backup-*; do bk=$f; done
check "사본은 고치기 전 내용" [ "$(cat "$bk")" = 'export A=1' ]
cp "$RC" "$W/rc.after1"
# 두 번째: 줄도 사본도 늘지 않음
run_setup - --yes
check "두 번 돌려도 rc가 그대로" cmp -s "$RC" "$W/rc.after1"
check "두 번 돌려도 사본이 늘지 않음" [ "$(ncopies "$RC")" = 1 ]

# --- 줄이 이미 있으면 그대로(사본도 없음)
reset_env; standard_tsv
printf '%s\n%s\n' "$STARSHIP_LINE" "$FZF_LINE" > "$RC"; cp "$RC" "$W/rc.orig"
run_setup - --yes
check "줄이 이미 있으면 rc 그대로" cmp -s "$RC" "$W/rc.orig"
check "고칠 것이 없으면 사본 없음" [ "$(ncopies "$RC")" = 0 ]

# --- rc 파일이 없으면 새로 만듦(사본 없음)
reset_env; standard_tsv
run_setup - --yes
check "rc가 없으면 새로 만듦" [ -f "$RC" ]
check "새로 만든 rc에 줄" [ "$(count "$RC" "$STARSHIP_LINE")" = 1 ]
check "새로 만들면 사본 없음" [ "$(ncopies "$RC")" = 0 ]

# --- rc가 심볼릭 링크면 링크 유지
reset_env; standard_tsv
mkdir -p "$W/dot"; printf 'export B=2\n' > "$W/dot/zshrc"
ln -s "$W/dot/zshrc" "$RC"
run_setup - --yes
check "링크가 그대로 링크" [ -L "$RC" ]
check "링크 대상 경로가 그대로" [ "$(readlink "$RC")" = "$W/dot/zshrc" ]
check "링크 대상 파일에 줄이 들어감" [ "$(count "$W/dot/zshrc" "$STARSHIP_LINE")" = 1 ]

# --- --no-rc
reset_env; standard_tsv
printf 'export A=1\n' > "$RC"; cp "$RC" "$W/rc.orig"
run_setup - --yes --no-rc
check "no-rc: 설치는 함" [ -f "$W/marks/starship" ]
check "no-rc: rc는 그대로" cmp -s "$RC" "$W/rc.orig"
check "no-rc: 사본 없음" [ "$(ncopies "$RC")" = 0 ]

# --- 설치 명령 실패: 그 도구만 실패, 다음은 계속, 종료 코드 1
reset_env
write_tsv "$RC" \
  "$(tool starship 0 'exit 7' "$STARSHIP_LINE")" \
  "$(tool lazygit 0 "printf x > '$W/marks/lazygit'" -)"
run_setup - --yes
check "실패가 있으면 종료 코드 1" [ "$RC_CODE" = 1 ]
check "실패 뒤에도 다음 도구를 깜" [ -f "$W/marks/lazygit" ]
check "실패한 도구의 rc 줄은 넣지 않음" lacks "$RC" starship
check "요약에 실패한 도구 이름" has "$W/out" starship

# --- 첫 줄이 #kkaebi-tools 1이 아니면 멈춤
reset_env
{ printf '#kkaebi-tools 2\nrc\t%s\n' "$RC"; tool starship 0 "printf x > '$W/marks/starship'" "$STARSHIP_LINE"; printf '\n'; } > "$FAKE_TSV"
run_setup - --yes
check "형식 판이 다르면 0이 아닌 종료" [ "$RC_CODE" != 0 ]
check "형식 판이 다르면 아무것도 안 함" nothing_done

# --- 모르는 도구 id
reset_env; standard_tsv
run_setup - --yes nonesuch
check "모르는 도구 id는 오류" [ "$RC_CODE" != 0 ]
check "모르는 도구 id면 아무것도 안 깜" [ -z "$(ls "$W/marks")" ]
run_setup - --yes lazygit
check "도구 id를 주면 그것만 깜(lazygit)" [ -f "$W/marks/lazygit" ]
check "도구 id를 주면 그것만 깜(starship 아님)" [ ! -e "$W/marks/starship" ]
run_setup - --bogus
check "모르는 옵션은 오류" [ "$RC_CODE" != 0 ]

# --- 공백·따옴표·$(...)·| 가 든 글은 글자 그대로
reset_env
# shellcheck disable=SC2016
EVIL_LINE='eval "$(starship init zsh)" | cat; echo '"'"'q'"'"' && touch '"$W"'/evil'
write_tsv "$RC" \
  "$(tool starship 0 "printf 'a b' > '$W/marks/with space'" "$EVIL_LINE")" \
  "$(tool fzf 0 "printf x > '$W/marks/fzf'" 'fzf --fish | source')"
run_setup - --yes
check "특수 글자가 든 줄이 그대로 들어감" [ "$(count "$RC" "$EVIL_LINE")" = 1 ]
check "파이프가 든 줄도 그대로" [ "$(count "$RC" 'fzf --fish | source')" = 1 ]
check "걸 줄을 평가하지 않음" [ ! -e "$W/evil" ]
check "공백 든 명령도 돎" [ -f "$W/marks/with space" ]

# --- 걸 줄 안의 도구 명령이 이 컴퓨터의 판에서 오류면 더하지 않는다(#1204, Ubuntu 24.04의 fzf 0.44는 --zsh를 모름)
reset_env
mkdir -p "$W/oldbin"
cat > "$W/oldbin/fzf" <<'OLD'
#!/bin/sh
echo "unknown option: $1" >&2
exit 2
OLD
cat > "$W/oldbin/starship" <<'NEW'
#!/bin/sh
echo "# starship init $2"
NEW
chmod 755 "$W/oldbin/fzf" "$W/oldbin/starship"
write_tsv "$RC" \
  "$(tool starship 1 - "$STARSHIP_LINE")" \
  "$(tool fzf 1 - "$FZF_LINE")"
TOOLBIN="$W/oldbin" run_setup - --yes
check "오류 나는 줄은 더하지 않음(fzf)" lacks "$RC" "$FZF_LINE"
check "돌아가는 줄은 더함(starship)" [ "$(count "$RC" "$STARSHIP_LINE")" = 1 ]
check "더하지 않은 까닭을 알림" has "$W/out" "unknown option: --zsh"
check "요약에 더하지 않은 줄" has "$W/out" "설정 파일에 더하지 않음: fzf"
check "줄을 더하지 않은 것은 실패가 아님" [ "$RC_CODE" = 0 ]
# bash·fish 꼴도 안쪽 명령만 본다
# shellcheck disable=SC2016  # 글자 그대로 넣는 줄
FZF_BASH='eval "$(fzf --bash)"'
write_tsv "$RC" "$(tool fzf 1 - "$FZF_BASH")"
TOOLBIN="$W/oldbin" run_setup - --yes
check "eval 꼴도 확인(fzf --bash)" lacks "$RC" "$FZF_BASH"
write_tsv "$RC" "$(tool fzf 1 - 'fzf --fish | source')"
TOOLBIN="$W/oldbin" run_setup - --yes
check "파이프 꼴도 확인(fzf --fish)" lacks "$RC" 'fzf --fish | source'
# dry-run은 도구를 돌리지 않는다
rm -f "$RC"
write_tsv "$RC" "$(tool fzf 1 - "$FZF_LINE")"
TOOLBIN="$W/oldbin" run_setup - --dry-run
check "dry-run은 확인하지 않고 더할 줄을 보임" has "$W/out" "더할 줄: $FZF_LINE"

# --- bash: .bash_profile을 새로 만들 때 있던 .profile이 가려지지 않게 먼저 읽는다(#1208)
reset_env
BP=$HOME_DIR/.bash_profile
# shellcheck disable=SC2016  # 글자 그대로 넣는 줄
SS_BASH='eval "$(starship init bash)"'
# shellcheck disable=SC2016
PROFILE_LINE='[ -r "$HOME/.profile" ] && . "$HOME/.profile"'
printf 'export FROM_PROFILE=1\n' > "$HOME_DIR/.profile"
write_tsv "$BP" "$(tool starship 1 - "$SS_BASH")"
run_setup - --yes
check ".bash_profile을 만듦" [ -f "$BP" ]
check ".profile을 읽는 줄이 먼저" [ "$(grep -v '^#' "$BP" | head -1)" = "$PROFILE_LINE" ]
check "걸 줄도 들어감" [ "$(count "$BP" "$SS_BASH")" = 1 ]
check ".profile은 그대로" [ "$(cat "$HOME_DIR/.profile")" = "export FROM_PROFILE=1" ]
run_setup - --yes
check "두 번 돌려도 .profile 줄은 하나" [ "$(count "$BP" "$PROFILE_LINE")" = 1 ]
# .bash_profile이 이미 있으면 .profile 줄을 넣지 않는다
reset_env
printf 'export A=1\n' > "$BP"
printf 'export FROM_PROFILE=1\n' > "$HOME_DIR/.profile"
write_tsv "$BP" "$(tool starship 1 - "$SS_BASH")"
run_setup - --yes
check "있던 .bash_profile에는 .profile 줄을 넣지 않음" lacks "$BP" '.profile"'
# .profile이 없으면 넣지 않는다
reset_env
write_tsv "$BP" "$(tool starship 1 - "$SS_BASH")"
run_setup - --yes
check ".profile이 없으면 .profile 줄 없음" lacks "$BP" '.profile"'

printf '통과 %s, 실패 %s (%s)\n' "$PASSES" "$FAILS" "$SUT_SH"
[ "$FAILS" = 0 ]
