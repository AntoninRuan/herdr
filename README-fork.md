# herdr, fork

This `fork` branch is [herdr](https://github.com/herdrdev/herdr) with a few
tmux-like additions. Every addition sits behind a config option or an unbound
key, so with an empty config the fork behaves like upstream. Each addition is
one commit on top of upstream `master`, and its commit message describes it:

```sh
git fetch https://github.com/herdrdev/herdr.git master
git log FETCH_HEAD..fork
```

The fork's options are documented with upstream's in
`docs/next/website/src/data/config-reference.json`. `herdr config check`
validates a config. The official binary warns about the fork's options and
ignores them, so one config works with both. `herdr update` is refused in fork
builds, because it would replace them with the official release.

Linux x86_64 only for now. Builds print a version like `0.9.5-fork.<build-id>`.

## Install a release

Each push to `fork` publishes a static binary, version `0.9.5-fork.<n>` with
release tag `fork-<n>`, on the
[releases page](https://github.com/AntoninRuan/herdr/releases). To install the
latest one as `~/.local/bin/herdr`:

```sh
curl -fsSL https://raw.githubusercontent.com/AntoninRuan/herdr/fork/scripts/fork-install.sh | bash
```

Add `-s -- fork-<n>` after `bash` to pick a release. The script checks the binary
against the sha256 published with it. `HERDR_INSTALL_DIR` changes the
directory, like upstream's installer.

## Build from source

Needs [rustup](https://rustup.rs/), which installs the Rust toolchain pinned
in `rust-toolchain.toml`.

```sh
git clone -b fork https://github.com/AntoninRuan/herdr.git
cd herdr
scripts/fork-install.sh --build
```

The vendored libghostty-vt needs Zig 0.16.0. The script uses `$ZIG` if set,
then `zig` from your `PATH` if it is 0.16.0. Otherwise it downloads the
official Zig 0.16.0 tarball once, checks it against a sha256 pinned in the
script, and keeps it in `~/.local/share/zig-0.16.0`.

The script builds a release binary, installs it as `~/.local/bin/herdr`, then
prints its version and sha256. The build id defaults to
`<commit count>.g<short sha>`, with `.dirty` for uncommitted changes; pass
another one after `--build`.

## Switch a running server

A running server switches to the new binary without losing panes:

```sh
herdr server live-handoff --import-exe "$HOME/.local/bin/herdr"
```

Key handling lives in the client, so detach and run `herdr` again afterwards.

To go back to the official release, run upstream's installer
(`curl -fsSL https://herdr.dev/install.sh | sh`) and the same handoff.

## Releasing

Push to `fork`. `.github/workflows/fork-release.yml` builds the binary, checks
its version, and publishes it with its sha256 as release `fork-<n>`, where
`<n>` is the workflow's run number. Runs go one at a time, and a newer push
replaces one still waiting, so the latest release is always the newest push.
Upstream's own workflows stay idle:
they run only for `herdrdev/herdr`, on `master`, on pull requests, or on `v*`
and `preview-*` tags.

The `fork` branch is rebased onto upstream from time to time, so after a
rebase use `git pull --rebase` or reset to `origin/fork`.

## License

herdr is licensed under Apache-2.0 (see `LICENSE`). This branch modifies it;
the modifications are the commits listed by the `git log` command above.
