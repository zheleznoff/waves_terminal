use crate::palette::find_palette_index;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub palette_idx: usize,
    pub speed: f32,
    pub fps: u32,
    pub use_background: bool,
    pub hud_pinned: bool,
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
            hud_pinned: false,
            snapshot_steps: None,
            snapshot_size: None,
        }
    }
}

pub enum CliAction {
    Run(AppConfig),
    ShowHelp,
}

pub fn parse_args<I>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = AppConfig::default();
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(CliAction::ShowHelp),
            "-p" | "--palette" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "Missing value for --palette".to_string())?;
                cfg.palette_idx = find_palette_index(&val).ok_or_else(|| {
                    format!(
                        "Unknown palette '{}'. Available: aegean, moonlit, golden, ink",
                        val
                    )
                })?;
            }
            "-s" | "--speed" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "Missing value for --speed".to_string())?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid speed '{}'", val))?;
                cfg.speed = parsed.clamp(0.15, 4.0);
            }
            "--fps" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "Missing value for --fps".to_string())?;
                let parsed: u32 = val.parse().map_err(|_| format!("Invalid fps '{}'", val))?;
                cfg.fps = parsed.clamp(15, 120);
            }
            "-t" | "--transparent" => {
                cfg.use_background = false;
            }
            "--hud" => {
                cfg.hud_pinned = true;
            }
            "--snapshot" => {
                let val = iter.next().unwrap_or_else(|| "120".to_string());
                let steps: usize = val
                    .parse()
                    .map_err(|_| format!("Invalid snapshot steps '{}'", val))?;
                cfg.snapshot_steps = Some(steps);
            }
            "--size" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "Missing value for --size (expected WxH)".to_string())?;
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

pub fn print_help() {
    println!(
        "\
waves_terminal — премиальная плавная ASCII-анимация прилива и отлива

ИСПОЛЬЗОВАНИЕ:
  waves_terminal [ОПЦИИ]

ОПЦИИ:
  -p, --palette <имя>   Цветовая палитра: aegean (по умолч.), moonlit, golden, ink
  -s, --speed <число>   Скорость течения времени (0.15 .. 4.0, по умолч. 1.0)
      --fps <число>     Частота кадров (15 .. 120, по умолч. 60)
  -t, --transparent     Прозрачный фон терминала (только цветные ASCII-символы)
      --hud             Всегда показывать строку состояния внизу
  -h, --help            Показать эту справку

УПРАВЛЕНИЕ ВНУТРИ ПРИЛОЖЕНИЯ:
  c / 1-4               Сменить палитру (Aegean / Moonlit / Golden / Ink)
  b                     Переключить фон воды (глубокий градиент / прозрачный)
  + / - (или ↑ / ↓)     Плавно ускорить / замедлить прилив (0 — сброс к 1.0x)
  Space                 Пауза / продолжить
  h                     Показать / скрыть строку состояния
  q / Esc / Ctrl+C      Выход"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_palette_speed_and_flags() {
        let args = vec![
            "--palette".to_string(),
            "golden".to_string(),
            "--speed".to_string(),
            "1.5".to_string(),
            "--transparent".to_string(),
            "--hud".to_string(),
        ];
        match parse_args(args).unwrap() {
            CliAction::Run(cfg) => {
                assert_eq!(cfg.palette_idx, 2);
                assert!((cfg.speed - 1.5).abs() < 1e-6);
                assert!(!cfg.use_background);
                assert!(cfg.hud_pinned);
            }
            CliAction::ShowHelp => panic!("expected Run"),
        }
    }

    #[test]
    fn rejects_unknown_palette() {
        let args = vec!["--palette".to_string(), "neon".to_string()];
        assert!(parse_args(args).is_err());
    }
}
