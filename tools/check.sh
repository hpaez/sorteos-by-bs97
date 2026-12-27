#!/bin/sh
# The checks that run on this computer. The Git hooks call it, and it can be run by hand:
#
#   sh tools/check.sh commit   format of what is about to be committed
#   sh tools/check.sh push     lints, tests and audits of what changed since main
#   sh tools/check.sh all      lints, tests and audits of everything
set -eu
cd "$(dirname "$0")/.."

step() {
    echo "==> $*" >&2
    "$@"
}

# Whether any of the changed files matches the pattern.
changed() {
    echo "$files" | grep -Eq "$1"
}

# Runs a mise task in app/ or server/, with their packages as locked.
task() {
    (
        cd "$1"
        if [ ! -e node_modules/.package-lock.json ] ||
            [ package-lock.json -nt node_modules/.package-lock.json ]; then
            step mise run install
        fi
        step mise run "$2"
    )
}

check_commit() {
    files=$(git diff --cached --name-only --diff-filter=d)
    # Conflict markers and trailing spaces.
    git diff --cached --check
    if changed '^(crates|app)/.*\.rs$'; then step cargo fmt --all --check; fi
    if changed '^tools/xtask/'; then step cargo fmt --manifest-path tools/xtask/Cargo.toml --check; fi
}

check_code() {
    # The audits ask the internet, so they run only when a dependency changes.
    if changed '^Cargo\.lock$'; then step cargo audit; fi
    if changed '^app/package-lock\.json$'; then task app audit; fi
    if changed '^server/package-lock\.json$'; then task server audit; fi

    if changed '^app/(src/|[^/]*$)|^locales/'; then
        task app check
        task app build
    fi
    if changed '^Cargo\.|^crates/|^app/src-tauri/|^locales/|^clippy\.toml$|^rust-toolchain\.toml$'; then
        # The app's crate embeds the window, so it doesn't compile without its files.
        if [ ! -d app/dist ]; then task app build; fi
        step cargo fmt --all --check
        step cargo clippy --workspace --all-targets -- -D warnings
        step cargo test --workspace --quiet
    fi
    if changed '^tools/xtask/'; then
        step cargo clippy --manifest-path tools/xtask/Cargo.toml -- -D warnings
    fi
    if changed '^server/'; then
        task server check
        task server test
    fi
}

check_push() {
    # A stack pushes several branches in a row: the same files are checked only once.
    passed="$(git rev-parse --git-path checked-tree)"
    tree=$(git rev-parse 'HEAD^{tree}')
    clean=$(git status --porcelain)
    if [ -z "$clean" ] && [ "$(cat "$passed" 2>/dev/null)" = "$tree" ]; then
        echo "Already checked" >&2
        return
    fi
    base=$(git merge-base HEAD origin/main)
    files=$(git diff --name-only "$base")
    check_code
    if [ -z "$clean" ]; then echo "$tree" >"$passed"; fi
}

case "${1:-}" in
commit) check_commit ;;
push) check_push ;;
all)
    files=$(git ls-files)
    check_code
    ;;
*)
    echo "Usage: sh tools/check.sh commit|push|all" >&2
    exit 2
    ;;
esac
