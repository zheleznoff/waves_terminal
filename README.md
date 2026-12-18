# waves

Медленная, плавная и ламповая ASCII-анимация прилива и отлива воды в терминале на Rust без внешних зависимостей.

## Установка

### 1. Через Cargo (напрямую из GitHub)
```bash
cargo install --git https://github.com/zheleznoff/waves_terminal.git
```

После установки команда `waves` сразу доступна в терминале:
```bash
waves
```

### 2. Готовый бинарник из GitHub Releases
Скачай архив для своей платформы со страницы [Releases](https://github.com/zheleznoff/waves_terminal/releases), распакуй и перенеси `waves` в `/usr/local/bin` (или `~/.local/bin`):

```bash
tar -xzf waves-v0.1.0-aarch64-apple-darwin.tar.gz
sudo mv waves-v0.1.0-aarch64-apple-darwin/waves /usr/local/bin/
waves
```

### 3. Локальная сборка из исходников
```bash
cargo build --release
cargo install --path .
```

## Параметры CLI

```bash
waves [ОПЦИИ]
```

| Флаг | По умолчанию | Описание |
| --- | --- | --- |
| `-s, --speed <число>` | `1.0` | Скорость течения времени (`0.15 .. 4.0`) |
| `-p, --palette <имя>` | `aegean` | Цветовая тема: `aegean`, `moonlit`, `golden`, `ink` |
| `--tide-period <сек>` | `20` | Длительность полного цикла прилива и отлива (`6 .. 60`) |
| `--scale <число>` | `1.0` | Масштаб волн (`0.5 .. 2.5`) |
| `--foam <число>` | `1.0` | Интенсивность морской пены (`0.0 .. 2.0`) |
| `--fps <число>` | `60` | Частота кадров (`15 .. 120`) |
| `-t, --transparent` | выкл. | Прозрачный фон терминала (только символы) |
| `--hud` | авто | Всегда показывать строку состояния внизу |
| `--no-hud` | авто | Скрыть строку состояния при запуске |
| `--list-palettes` | — | Вывести список доступных тем |
| `-V, --version` | — | Показать версию |
| `-h, --help` | — | Показать справку |

### Примеры запуска
```bash
waves --speed 0.7 --palette golden
waves --palette moonlit --tide-period 28 --foam 0.8
waves --transparent --no-hud --speed=0.6
```

## Управление внутри анимации

- `c` или `1`–`4` — переключить палитру
- `b` — переключить градиентный фон воды / прозрачный фон терминала
- `+` / `-` (или `↑` / `↓`) — ускорить / замедлить течение (`0` — сброс к `1.0x`)
- `Space` — пауза / продолжить
- `h` — закрепить / скрыть строку состояния
- `q` / `Esc` / `Ctrl+C` — выход

## Публикация нового релиза

При пуше тега вида `v*` GitHub Actions автоматически собирает релизные архивы для macOS (Apple Silicon, Intel) и Linux и публикует их в GitHub Releases:

```bash
git tag v0.1.0
git push origin main --tags
```

## Лицензия

[MIT](LICENSE)
