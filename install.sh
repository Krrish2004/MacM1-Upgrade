#!/bin/bash
# Run in a foreground macOS Terminal. The whole script is read before main runs.
set -euo pipefail
umask 077

fail() {
    printf 'M1 Air: %s\n' "$*" >&2
    exit 1
}

rust_ready() {
    [[ $(rustc --version 2>/dev/null) == "rustc 1.88.0 "* ]] &&
        [[ $(cargo --version 2>/dev/null) == "cargo 1.88.0 "* ]] &&
        rustfmt --version >/dev/null 2>&1
}

prepare_rust() {
    if rust_ready; then
        return
    fi
    # Isolate the fallback from the user's default toolchain and shell startup.
    export RUSTUP_HOME="$HOME/Library/Caches/M1Air/rustup"
    export CARGO_HOME="$HOME/Library/Caches/M1Air/cargo"
    export PATH="$CARGO_HOME/bin:$PATH"
    if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
        echo 'Installing a private copy of Rust 1.88.0 for M1 Air…'
        /usr/bin/curl -qfsS --proto '=https' --retry 2 \
          https://static.rust-lang.org/rustup/archive/1.29.4/aarch64-apple-darwin/rustup-init \
          -o "$work/rustup-init"
        local digest
        digest=$(/usr/bin/shasum -a 256 "$work/rustup-init")
        [[ ${digest%% *} == 217d1f3386b158fa54c14e234bf59b060abfb955d511e2603e94ace0467796f8 ]] ||
            fail 'Rust installer checksum mismatch.'
        chmod 700 "$work/rustup-init"
        "$work/rustup-init" -y --no-modify-path --profile minimal --default-toolchain none
    fi
    "$CARGO_HOME/bin/rustup" toolchain install 1.88.0 --profile minimal --component rustfmt --no-self-update
    export RUSTUP_TOOLCHAIN=1.88.0
    rust_ready || fail 'Rust 1.88.0, Cargo or rustfmt unavailable after setup.'
}

main() {
    local repo=Krrish2004/MacM1-Upgrade mode=apply
    case "$#:${1:-}" in
        0:) ;;
        1:--plan) mode=plan ;;
        *) fail 'Usage: install.sh [--plan]' ;;
    esac
    [[ $EUID != 0 && -t 0 && -t 1 && -z ${SSH_CONNECTION:-} && -z ${SSH_TTY:-} ]] ||
        fail 'Use a local foreground Terminal without sudo.'
    local group foreground
    read -r group foreground < <(/bin/ps -o pgid=,tpgid= -p "$$")
    [[ "$group" == "$foreground" ]] || fail 'Run in the foreground of your Terminal.'
    [[ $(uname -sm) == 'Darwin arm64' && $(/usr/sbin/sysctl -n hw.model) == MacBookAir10,1 &&
       $(/usr/bin/sw_vers -buildVersion) == 26C91 ]] ||
        fail 'Requires a native arm64 Terminal on MacBookAir10,1, macOS build 26C91.'
    [[ $(stat -f %u /dev/console) == "$EUID" ]] || fail 'Run as the logged-in desktop user.'
    if ! /usr/bin/xcode-select -p >/dev/null 2>&1 || ! /usr/bin/xcrun --sdk macosx --show-sdk-path >/dev/null; then
        fail 'Install Apple Command Line Tools with xcode-select --install first.'
    fi
    export GH_PROMPT_DISABLED=1 GIT_TERMINAL_PROMPT=0
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    echo 'Cloning M1 Air into a temporary directory…'
    local source="$work/source" revision=${M1AIR_REV:-}
    local flags=(--quiet --branch main)
    if [[ -n $revision ]]; then
        [[ $revision =~ ^[a-f0-9]{40}$ ]] || fail 'Expected a full commit ID.'
    else
        flags+=(--depth 1)
    fi
    if command -v gh >/dev/null && gh auth status --hostname github.com >/dev/null 2>&1 &&
        GIT_SSH_COMMAND='ssh -o BatchMode=yes -o StrictHostKeyChecking=yes' \
        gh repo clone "github.com/$repo" "$source" -- "${flags[@]}"; then
        echo 'Cloned with GitHub CLI.'
    else
        source="$work/public"
        /usr/bin/git -c credential.helper= clone "${flags[@]}" \
            "https://github.com/$repo.git" "$source"
    fi
    if [[ -n $revision ]]; then
        /usr/bin/git -C "$source" cat-file -e "$revision^{commit}" 2>/dev/null ||
            fail "Pinned commit $revision is unavailable. No build started."
        /usr/bin/git -C "$source" checkout --quiet --detach "$revision"
        [[ $(/usr/bin/git -C "$source" rev-parse HEAD) == "$revision" ]] || fail 'Revision mismatch.'
    fi
    printf 'Building revision %s\n' "$(/usr/bin/git -C "$source" rev-parse HEAD)"
    local root="$HOME/Library/Application Support/M1Air" build cli check
    [[ ! -L "$root" ]] || fail 'Unexpected symbolic link at the application directory.'
    mkdir -p "$root"
    [[ -O "$root" && $(stat -f %Lp "$root") == 700 ]] || fail 'Expected a private M1Air directory.'
    (
        cd "$source"
        prepare_rust
        echo 'Building and testing M1 Air…'
        ./packaging/build.zsh >"$work/build.log" 2>&1 || {
            tail -40 "$work/build.log" >&2
            fail 'Build or package checks failed.'
        }
    )
    # Stay in the caller's directory so legacy Dock ownership remains visible.
    [[ ! -e "$root/current" || -L "$root/current" ]] || fail 'Existing current directory preserved.'
    build=$(mktemp -d "$root/build.XXXXXXXX")
    cp -R "$source/dist/current/M1Air/." "$build/"
    cli="$build/m1-air"
    "$cli" doctor > "$work/doctor.json"
    for check in supported_candidate check_probe scale_probe; do
        [[ $(/usr/bin/plutil -extract "$check" raw "$work/doctor.json") == true ]] ||
            fail "Preflight failed: $check"
    done
    ln -sfn "$build" "$root/current"
    echo 'Recovery command'
    printf '"%s/current/m1-air" undo\n' "$root"
    if [[ $mode == plan ]]; then
        "$build/m1-air" plan
    else
        "$build/m1-air" apply -y
    fi
}

main "$@" </dev/tty
