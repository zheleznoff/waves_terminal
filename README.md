# waves

A slow, smooth, zero-dependency ASCII ocean tide animation for the terminal, written in Rust.

## Installation

### 1. Install with Cargo (directly from GitHub)
```bash
cargo install --git https://github.com/zheleznoff/waves_terminal.git
```

Once installed, run `waves` from anywhere in your terminal:
```bash
waves
```

### 2. Prebuilt Binaries (GitHub Releases)
Download the archive for your platform from [Releases](https://github.com/zheleznoff/waves_terminal/releases), extract it, and move `waves` onto your `PATH` (for example `/usr/local/bin` or `~/.local/bin`):

```bash
tar -xzf waves-v0.2.0-aarch64-apple-darwin.tar.gz
sudo mv waves-v0.2.0-aarch64-apple-darwin/waves /usr/local/bin/
waves
```

### 3. Build from Source
```bash
cargo build --release
cargo install --path .
```

## CLI Options

```bash
waves [OPTIONS]
```

| Flag | Default | Description |
| --- | --- | --- |
| `-s, --speed <num>` | `1.0` | Playback speed multiplier (`0.15 .. 4.0`) |
| `-p, --palette <name>` | `aegean` | Color palette: `aegean`, `moonlit`, `golden`, `ink` |
| `-d, --direction <1-8\|name>` | `1` (`tl-br`) | Wave flow direction index (`1..8`) or name (alias: `--dir`) |
| `--tide-period <secs>` | `20` | Full flood/ebb tide cycle duration (`6 .. 60`) |
| `--scale <num>` | `1.0` | Wave scale multiplier (`0.5 .. 2.5`) |
| `--foam <num>` | `1.0` | Sea foam intensity (`0.0 .. 2.0`) |
| `--fps <num>` | `60` | Target frame rate (`15 .. 120`) |
| `-t, --transparent` | off | Transparent terminal background (glyphs only) |
| `-k, --keep-awake` | off | Prevent display sleep / idle lock while running (`--caffeine` alias; uses `caffeinate` on macOS and `systemd-inhibit` on Linux) |
| `--hud` | auto | Always display the bottom status bar |
| `--no-hud` | auto | Hide the initial status bar on startup |
| `--list-palettes` | — | Print available color palettes |
| `--list-directions` | — | Print wave direction indices (`1..8`) and names |
| `-V, --version` | — | Print version information |
| `-h, --help` | — | Print help information |

### Wave Directions (`-d` / `--direction`)

Pass either the numeric index (`1`–`8`) or the short name:

| Index | Name | Flow Direction |
| :---: | --- | --- |
| `1` | `tl-br` | Top-Left -> Bottom-Right *(default)* |
| `2` | `tr-bl` | Top-Right -> Bottom-Left |
| `3` | `br-tl` | Bottom-Right -> Top-Left |
| `4` | `bl-tr` | Bottom-Left -> Top-Right |
| `5` | `l-r` (`left`) | Left -> Right |
| `6` | `r-l` (`right`) | Right -> Left |
| `7` | `t-b` (`top`) | Top -> Bottom |
| `8` | `b-t` (`bottom`) | Bottom -> Top |

### Examples
```bash
waves --speed 0.7 --palette golden
waves -d 5 --palette moonlit --keep-awake
waves --direction tr-bl --tide-period 28
waves --transparent --no-hud --speed=0.6
```

## Interactive Controls

- `c` or `1`–`4` — switch color palette
- `d` — cycle wave direction (`1`–`8`)
- `b` — toggle ambient water background / transparent terminal background
- `+` / `-` (or `↑` / `↓`) — speed up / slow down flow (`0` resets to `1.0x`)
- `Space` — pause / resume
- `h` — pin / hide status bar
- `q` / `Esc` / `Ctrl+C` — quit

## Publishing a Release

Pushing a version tag (`v*`) triggers GitHub Actions to build and attach release archives for macOS (Apple Silicon & Intel) and Linux to GitHub Releases:

```bash
git tag v0.2.0
git push origin main --tags
```

## License

[MIT](LICENSE)
