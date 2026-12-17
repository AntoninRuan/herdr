#!/usr/bin/env bash
# Install the herdr fork as $HERDR_INSTALL_DIR/herdr (default ~/.local/bin).
#   fork-install.sh [tag]                download a release binary, the latest by default
#   fork-install.sh --build [build-id]   build this checkout
set -euo pipefail

repo=AntoninRuan/herdr
asset=herdr-linux-x86_64
dir=${HERDR_INSTALL_DIR:-$HOME/.local/bin}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

install_binary() {
    mkdir -p "$dir"
    install -m 755 "$1" "$dir/.herdr.new"
    mv -f "$dir/.herdr.new" "$dir/herdr"
    "$dir/herdr" --version
    sha256sum "$dir/herdr"
}

if [[ ${1:-} != --build ]]; then
    [[ $(uname -sm) == "Linux x86_64" ]] || { echo "release binaries are Linux x86_64 only" >&2; exit 1; }
    if [[ -n ${1:-} ]]; then
        url=https://github.com/$repo/releases/download/$1
    else
        url=https://github.com/$repo/releases/latest/download
    fi
    curl -fL --proto '=https' -o "$tmp/$asset" "$url/$asset"
    curl -fsSL --proto '=https' -o "$tmp/$asset.sha256" "$url/$asset.sha256"
    (cd "$tmp" && sha256sum -c --quiet "$asset.sha256")
    install_binary "$tmp/$asset"
    exit
fi

cd "$(dirname "$0")/.."

if [[ -n ${2:-} ]]; then
    id=$2
else
    id=$(git rev-list --count HEAD).g$(git rev-parse --short HEAD)
    [[ -z $(git status --porcelain --untracked-files=no) ]] || id+=.dirty
fi

zig_version=0.16.0
zig_sha256=70e49664a74374b48b51e6f3fdfbf437f6395d42509050588bd49abe52ba3d00
zig_dir=${XDG_DATA_HOME:-$HOME/.local/share}/zig-$zig_version
if [[ -z ${ZIG:-} && $(zig version 2>/dev/null) != "$zig_version" ]]; then
    if [[ ! -x $zig_dir/zig ]]; then
        [[ $(uname -sm) == "Linux x86_64" ]] || { echo "install Zig $zig_version and set ZIG" >&2; exit 1; }
        curl -fL --proto '=https' -o "$tmp/zig.tar.xz" \
            "https://ziglang.org/download/$zig_version/zig-x86_64-linux-$zig_version.tar.xz"
        echo "$zig_sha256  $tmp/zig.tar.xz" | sha256sum -c --quiet
        mkdir "$tmp/zig"
        tar -xJf "$tmp/zig.tar.xz" -C "$tmp/zig" --strip-components=1
        mkdir -p "$(dirname "$zig_dir")"
        mv "$tmp/zig" "$zig_dir"
    fi
    export ZIG=$zig_dir/zig
fi

HERDR_BUILD_CHANNEL=fork HERDR_BUILD_ID=$id cargo build --locked --release
install_binary "${CARGO_TARGET_DIR:-target}/release/herdr"
