# Suppa-Terminal

[Project website](https://suppaman80.github.io/Suppa-Terminal/)

[Download the Linux x86_64 AppImage](https://github.com/suppaman80/Suppa-Terminal/releases/latest).
Make the downloaded file executable before launching it.

Suppa-Terminal is a native Linux terminal built with Rust, egui, and an
embedded Alacritty terminal backend. Its command catalog adapts to the
distribution selected at startup.

## Features

- Embedded interactive shell with PTY support.
- Dedicated startup screen with the detected distribution preselected.
- Startup choice between the user's default shell and clean Bash, when Bash is installed.
- Compact command table with a category selector above full-text search.
- Command information stays in a fixed panel below the terminal.
- Selecting a command opens a scrollable guide with syntax, options, variants,
  examples, and operational notes.
- Commands run only from the detail panel; parameterized commands can be edited first.
- Risk level for every command, a confirmation prompt before running the most
  destructive ones, and a note when the required tool is not on `PATH`.
- Favorites and a list of recently run commands, selectable as catalog filters.
- Collapsible command catalog and info panels: arrow buttons (`»` and `⏷`) hide
  them so the terminal grows, and the matching stripped bars (`«` and `⏶`)
  restore them.
- Draggable splitters between the terminal, info, and catalog panels resize them
  to taste; the sizes are remembered between sessions.
- One-click copy of the command or example to the system clipboard.
- Keyboard shortcuts for search, navigation, and interface zoom, with settings
  and favorites persisted between sessions.
- Dark, compact interface using the Suppa-Usb-Analyzer visual style.
- Readable typography with compact controls, adaptive startup cards, and
  independently scrolling command and guide panels.

The detected distribution and its catalog are cached and recomputed only when
the distribution selection changes.

The distribution selection controls the catalog only. The shell selection
chooses which system shell to launch; clean Bash is offered only when detected
and is not an isolated environment. Both modes execute commands on the host
with the current user's permissions.

## Command guides

The Fedora/Nobara catalog is the most detailed distribution guide and includes
DNF, Flatpak, systemd/journal, NetworkManager, network diagnostics, firewalld,
iptables, and nftables. Package-manager guides are also adapted for APT,
rpm-ostree/Flatpak on Bazzite, pacman, zypper, and apk. Systemd-based
distributions share service and journal guidance; Alpine has OpenRC-specific
service commands. Shared entries explain common tools such as `grep`, `find`,
`ping`, `tar`, `rsync`, and file permissions.

Comparable package guides cover installed packages, file ownership, history,
groups or patterns, and cache cleanup where the distribution provides them.
These are not always direct equivalents: package history and rollback differ,
and Bazzite uses an image-based system rather than a conventional package
manager. Review cleanup commands carefully before confirming them.

NetworkManager, Flatpak, firewall utilities, and other tools may be absent or
configured differently. Alpine often uses BusyBox and OpenRC: command options
can differ from GNU tools and some programs, including `sudo`, may need to be
installed separately. Check the local tool's help and configuration before
running a command. The catalog is a guide, not an exhaustive list or a
guarantee that every command works on every version or installation.

Additional guides cover mounted filesystems and SMART health, kernel and boot
diagnostics, USB/PCI devices and sensors, process and disk performance,
accounts and ACLs, DNS/path troubleshooting, Podman, and text/JSON pipelines
with tools such as `awk`, `jq`, `sort`, and `xargs`. The catalog search also
matches terms inside guide text, so options can be searched directly.

The Docker category provides practical CLI and Compose guides for container
lifecycle, images, builds, logs, storage, networking, registries, and cleanup.
Docker Engine and the Compose plugin are optional and are never installed by the
application. The first Docker entry explains installation using
distribution packages where available; on Bazzite and an unspecified
distribution it checks for the client and explains the limitations instead.
Compose package availability varies by distribution and version.
The catalog is not exhaustive: use `docker help`
and `docker <command> --help` for the commands supported by your version.
Review the Docker context before making changes; a rootful Docker daemon can
grant administrative control of its host. Cleanup and volume removal may
permanently delete data.

Firewall guidance is distribution-aware: UFW examples for Ubuntu/Debian,
firewalld examples for Fedora/Nobara and openSUSE, and read-only iptables and
nftables inspection commands elsewhere. Prefer the firewall manager already
configured on the system; direct iptables/nftables changes can conflict with
it and may not persist after reboot. Review commands before running them,
especially rules that open ports or change ownership and permissions.

The distribution selector changes the guide and catalog only. The application
checks `PATH` for the tools used by the catalog (for example UFW, firewalld,
Flatpak, Docker, Podman, `smartctl`, `jq`, and `tcpdump`) and shows a note in the
detail panel when a command's tool is not detected; it never installs anything.
Packet captures and diagnostic output can expose network names, addresses,
serial numbers, or application data, so inspect output before sharing it.

## Command safety, favorites, and recents

Each catalog entry is marked with a risk level derived from its command text:
`BASSO` for read-only inspection, `MEDIO` for operations that change installed
packages, services, or configuration, and `ALTO` for destructive commands such
as disk writes, `rm -rf`, partition tools, or daemon-wide cleanup. The risk
color is shown in the command table, in the hover tooltip, and as a badge in the
detail panel.

Commands classified as `ALTO` are not sent to the terminal immediately: a
confirmation window shows the exact command and requires an explicit action.
The classification is a heuristic based on text patterns, not a sandbox, so
review every command before running it.

Entries that share a common tool can be marked as favorites with the star button
in the detail panel; favorites are collected under the `★ Preferiti` filter in
the category selector. The last commands sent to the terminal (up to 30) are
collected under the `Recenti` filter. Both lists, the selected distribution, and
the interface zoom are stored in the configuration file and restored on the next
launch.

The command and example fields each have a `Copia` button that copies the text
to the system clipboard, so a command can be pasted and reviewed before running.

## Keyboard shortcuts

- `Ctrl+F` — focus the catalog search field.
- `Up` / `Down` — move the selection while the search field has focus.
- `Esc` — clear the search field.
- `Ctrl+Plus` / `Ctrl+Minus` — increase or decrease the interface zoom.
- `Ctrl+0` — reset the interface zoom to 100%.

The terminal itself keeps the standard bindings, including `Ctrl+Shift+C` and
`Ctrl+Shift+V` for copy and paste.

## Configuration

Settings are stored as TOML in
`$XDG_CONFIG_HOME/suppa-terminal/config` (defaulting to
`~/.config/suppa-terminal/config`). The file records the selected distribution,
the font scale, and the favorite and recent command lists. Delete the file to
reset every setting to its default.

## Run

```sh
cargo run
```

Run from a Linux desktop session with X11 or Wayland available.

## Build, test, and packaging

A `Makefile` wraps the common tasks:

```sh
make build     # debug build
make release   # optimized release build
make test      # run the test suite
make check     # cargo fmt --check and cargo check --all-targets
make install   # install the binary, icon, and launcher under ~/.local
```

`make install` honours `PREFIX` (default `$HOME/.local`):

```sh
make install PREFIX=/usr/local
```

`make uninstall` removes the installed binary, icon, and launcher.

A portable AppImage can be produced with `build-appimage.sh`; the result lands
in `artifacts/appimage/`. It expects `linuxdeploy` and
`linuxdeploy-plugin-appimage.AppImage` in `~/.cache/tauri`:

```sh
./build-appimage.sh
```

## Application icon

The icon follows the Suppa-Usb-Analyzer dark tile, violet-pink border, and blue
illuminated symbol style, using a terminal prompt instead of the USB symbol.
The editable source is `assets/suppa-terminal.svg`; the bundled window icon is
`assets/suppa-terminal.png` (512 x 512). The same icon appears next to the
application title on both the startup screen and terminal page. Native title
bar icon visibility depends on the Linux desktop and window decoration theme.

To install the launcher and icon for the current user, run `make install`
(see above). The equivalent manual steps are:

```sh
cargo build --release
install -Dm755 target/release/suppa-terminal "$HOME/.local/bin/suppa-terminal"
install -Dm644 assets/suppa-terminal.png "$HOME/.local/share/icons/hicolor/512x512/apps/suppa-terminal.png"
install -Dm644 suppa-terminal.desktop "$HOME/.local/share/applications/suppa-terminal.desktop"
```

Ensure `$HOME/.local/bin` is on your `PATH`. On Wayland, the desktop launcher
and its matching application ID allow the compositor to resolve the icon.

## License

Released under the GNU General Public License, version 3 or later
(GPL-3.0-or-later).
