#!/bin/sh
# Builds Zilch (target/release/zilch) on macOS or Linux, installing Rust
# with rustup first if it isn't there; if it's too old, it says how to
# update it.
set -eu

need_major=1
need_minor=88    # edition 2024's `let` chains

say() { printf 'build.sh: %s\n' "$*"; }
fail() { say "$*" >&2; exit 1; }

cd "$(dirname "$0")"

# A C linker: Rust needs one to link the program.
case "$(uname -s)" in
Darwin)
    if ! xcode-select -p >/dev/null 2>&1; then
        say "installing Apple's command line tools, which Rust needs to link"
        xcode-select --install || true
        fail "finish that installation in the window it opened, then run ./build.sh again"
    fi
    ;;
Linux)
    if ! command -v cc >/dev/null 2>&1; then
        if command -v apt-get >/dev/null 2>&1; then how="sudo apt-get install build-essential"
        elif command -v dnf >/dev/null 2>&1; then how="sudo dnf install gcc"
        elif command -v pacman >/dev/null 2>&1; then how="sudo pacman -S base-devel"
        elif command -v zypper >/dev/null 2>&1; then how="sudo zypper install gcc"
        elif command -v apk >/dev/null 2>&1; then how="sudo apk add build-base"
        else how="your system's package manager"
        fi
        fail "Rust needs a C compiler to link; install one with $how, then run ./build.sh again"
    fi
    ;;
*)
    say "this is for macOS and Linux; trying anyway"
    ;;
esac

# Rust, from a rustup installed before but not on PATH in this shell.
if ! command -v cargo >/dev/null 2>&1 && [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi

if ! command -v cargo >/dev/null 2>&1; then
    say "installing Rust with rustup (https://rustup.rs), into ~/.cargo and ~/.rustup"
    url=https://sh.rustup.rs
    if command -v curl >/dev/null 2>&1; then
        curl --proto '=https' --tlsv1.2 -sSf "$url" | sh -s -- -y --profile minimal
    elif command -v wget >/dev/null 2>&1; then
        wget --https-only -qO- "$url" | sh -s -- -y --profile minimal
    else
        fail "needs curl or wget to download rustup"
    fi
    . "$HOME/.cargo/env"
    installed=yes
fi

# Recent enough? If not, it says how to update it, and leaves that to you.
version=$(rustc --version | cut -d' ' -f2)
major=$(echo "$version" | cut -d. -f1)
minor=$(echo "$version" | cut -d. -f2)
if [ "$major" -lt "$need_major" ] || { [ "$major" -eq "$need_major" ] && [ "$minor" -lt "$need_minor" ]; }; then
    rustc_at=$(command -v rustc)
    if command -v rustup >/dev/null 2>&1; then
        how="update it with: rustup update stable, then run ./build.sh again"
    elif command -v brew >/dev/null 2>&1 && case "$rustc_at" in "$(brew --prefix)"/*) true ;; *) false ;; esac; then
        how="it's Homebrew's: update it with: brew upgrade rust, then run ./build.sh again"
    else
        how="it came from your system's packages ($rustc_at), which may not have $need_major.$need_minor yet: update it the way it was installed, or remove it and run ./build.sh again, which then installs Rust with rustup"
    fi
    fail "Rust $version is too old to build Zilch (it needs $need_major.$need_minor or later); $how"
fi

say "building with $(rustc --version)"
cargo build --release
say "built: $(pwd)/target/release/zilch"
if [ "${installed:-}" = yes ]; then
    say "Rust is in ~/.cargo/bin: a new shell has it on PATH, or in this one run: . \"\$HOME/.cargo/env\""
fi
