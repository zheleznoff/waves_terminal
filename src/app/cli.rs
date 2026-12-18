use crate::palette::{find_palette_index, PALETTES};
use crate::sim::SimParams;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudMode {
    Auto,
    Always,
    Hidden,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub palette_idx: usize,
    pub speed: f32,
    pub fps: u32,
    pub use_background: bool,
    pub keep_awake: bool,
    pub hud_mode: HudMode,
    pub sim_params: SimParams,
    pub snapshot_steps: Option<usize>,
    pub snapshot_size: Option<(usize, usize)>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            palette_idx: 0,
            speed: 1.0,
            fps: 60,
            use_background: true,
            keep_awake: false,
            hud_mode: HudMode::Auto,
            sim_params: SimParams::default(),
            snapshot_steps: None,
            snapshot_size: None,
        }
    }
}

pub enum CliAction {
    Run(AppConfig),
    ShowHelp,
    ShowVersion,
    ListPalettes,
}

pub fn parse_args<I>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = AppConfig::default();
    let mut iter = args.into_iter();

    while let Some(raw) = iter.next() {
        let (flag, inline_val) = match raw.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (raw, None),
        };

        let mut take_val = |name: &str| -> Result<String, String> {
            match inline_val.clone() {
                Some(v) if !v.is_empty() => Ok(v),
                _ => iter
                    .next()
                    .ok_or_else(|| format!("Missing value for {}", name)),
            }
        };

        match flag.as_str() {
            "-h" | "--help" => return Ok(CliAction::ShowHelp),
            "-V" | "--version" => return Ok(CliAction::ShowVersion),
            "--list-palettes" => return Ok(CliAction::ListPalettes),
            "-p" | "--palette" => {
                let val = take_val("--palette")?;
                cfg.palette_idx = find_palette_index(&val).ok_or_else(|| {
                    format!(
                        "Unknown palette '{}'. Use --list-palettes to see available themes.",
                        val
                    )
                })?;
            }
            "-s" | "--speed" => {
                let val = take_val("--speed")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid speed '{}'", val))?;
                cfg.speed = parsed.clamp(0.15, 4.0);
            }
            "--tide-period" => {
                let val = take_val("--tide-period")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid tide period '{}'", val))?;
                cfg.sim_params.tide_period = parsed.clamp(6.0, 60.0);
            }
            "--scale" => {
                let val = take_val("--scale")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid wave scale '{}'", val))?;
                cfg.sim_params.wave_scale = parsed.clamp(0.5, 2.5);
            }
            "--foam" => {
                let val = take_val("--foam")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid foam intensity '{}'", val))?;
                cfg.sim_params.foam_intensity = parsed.clamp(0.0, 2.0);
            }
            "--fps" => {
                let val = take_val("--fps")?;
                let parsed: u32 = val.parse().map_err(|_| format!("Invalid fps '{}'", val))?;
                cfg.fps = parsed.clamp(15, 120);
            }
            "-t" | "--transparent" => {
                cfg.use_background = false;
            }
            "-k" | "--keep-awake" | "--caffeine" => {
                cfg.keep_awake = true;
            }
            "--hud" => {
                cfg.hud_mode = HudMode::Always;
            }
            "--no-hud" => {
                cfg.hud_mode = HudMode::Hidden;
            }
            "--snapshot" => {
                let val = inline_val
                    .or_else(|| iter.next())
                    .unwrap_or_else(|| "120".to_string());
                let steps: usize = val
                    .parse()
                    .map_err(|_| format!("Invalid snapshot steps '{}'", val))?;
                cfg.snapshot_steps = Some(steps);
            }
            "--size" => {
                let val = take_val("--size")?;
                let (ws, hs) = val.split_once('x').ok_or_else(|| {
                    "Invalid --size format (expected WxH, e.g. 100x32)".to_string()
                })?;
                let w: usize = ws.parse().map_err(|_| "Invalid width in --size".to_string())?;
                let h: usize = hs
                    .parse()
                    .map_err(|_| "Invalid height in --size".to_string())?;
                cfg.snapshot_size = Some((w.max(20), h.max(10)));
            }
            other => {
                return Err(format!("Unknown argument '{}'. Use --help for usage.", other));
            }
        }
    }

    Ok(CliAction::Run(cfg))
}

pub fn print_version() {
    println!("waves {}", env!("CARGO_PKG_VERSION"));
}

pub fn print_palettes() {
    for p in PALETTES {
        println!("{:<10} {}", p.id, p.name);
    }
}

pub fn print_help() {
    println!(
        "\
waves {} — slow, smooth ASCII ocean tide animation for the terminal

USAGE:
  waves [OPTIONS]

OPTIONS:
  -s, --speed <num>          Playback speed multiplier (0.15 .. 4.0, default: 1.0)
  -p, --palette <name>       Color palette: aegean, moonlit, golden, ink
      --tide-period <secs>   Full flood/ebb tide cycle duration (6 .. 60, default: 20)
      --scale <num>          Wave scale multiplier (0.5 .. 2.5, default: 1.0)
      --foam <num>           Sea foam intensity (0.0 .. 2.0, default: 1.0)
      --fps <num>            Target frame rate (15 .. 120, default: 60)
  -t, --transparent          Use transparent terminal background (glyphs only)
  -k, --keep-awake           Prevent display sleep / idle lock while running (alias: --caffeine)
      --hud                  Always show the bottom status bar
      --no-hud               Hide the initial status bar on startup
      --list-palettes        List available color palettes
  -V, --version              Print version information
  -h, --help                 Print this help message

CONTROLS:
  c / 1-4                    Switch color palette
  b                          Toggle ambient water background / transparent
  + / - (or ↑ / ↓)           Adjust flow speed (0 resets to 1.0x)
  Space                      Pause / resume
  h                          Pin / hide status bar
  q / Esc / Ctrl+C           Quit",
        env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_palette_speed_and_simulation_params() {
        let args = [
            "--palette=golden",
            "--speed=0.75",
            "--tide-period",
            "30",
            "--scale=1.25",
            "--foam",
            "0.6",
            "--transparent",
            "--keep-awake",
            "--no-hud",
        ]
        .into_iter()
        .map(String::from);

        match parse_args(args).unwrap() {
            CliAction::Run(cfg) => {
                assert_eq!(cfg.palette_idx, 2);
                assert!((cfg.speed - 0.75).abs() < 1e-6);
                assert!((cfg.sim_params.tide_period - 30.0).abs() < 1e-6);
                assert!((cfg.sim_params.wave_scale - 1.25).abs() < 1e-6);
                assert!((cfg.sim_params.foam_intensity - 0.6).abs() < 1e-6);
                assert!(!cfg.use_background);
                assert!(cfg.keep_awake);
                assert_eq!(cfg.hud_mode, HudMode::Hidden);
            }
            _ => panic!("expected Run"),
        }
    }

    #[test]
    fn parses_version_and_list_palettes() {
        assert!(matches!(
            parse_args(["--version".to_string()]).unwrap(),
            CliAction::ShowVersion
        ));
        assert!(matches!(
            parse_args(["--list-palettes".to_string()]).unwrap(),
            CliAction::ListPalettes
        ));
    }

    #[test]
    fn rejects_unknown_palette() {
        let args = vec!["--palette".to_string(), "neon".to_string()];
        assert!(parse_args(args).is_err());
    }
}
