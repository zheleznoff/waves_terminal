#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    Quit,
    TogglePause,
    NextPalette,
    SelectPalette(usize),
    NextDirection,
    ToggleBackground,
    ToggleHud,
    SpeedUp,
    SpeedDown,
    ResetSpeed,
}

pub fn parse_input_bytes(bytes: &[u8], out: &mut Vec<InputEvent>) {
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            0x03 | b'q' | b'Q' => {
                out.push(InputEvent::Quit);
                i += 1;
            }
            b' ' => {
                out.push(InputEvent::TogglePause);
                i += 1;
            }
            b'c' | b'C' => {
                out.push(InputEvent::NextPalette);
                i += 1;
            }
            b'd' | b'D' => {
                out.push(InputEvent::NextDirection);
                i += 1;
            }
            b'1' => {
                out.push(InputEvent::SelectPalette(0));
                i += 1;
            }
            b'2' => {
                out.push(InputEvent::SelectPalette(1));
                i += 1;
            }
            b'3' => {
                out.push(InputEvent::SelectPalette(2));
                i += 1;
            }
            b'4' => {
                out.push(InputEvent::SelectPalette(3));
                i += 1;
            }
            b'b' | b'B' => {
                out.push(InputEvent::ToggleBackground);
                i += 1;
            }
            b'h' | b'H' => {
                out.push(InputEvent::ToggleHud);
                i += 1;
            }
            b'+' | b'=' => {
                out.push(InputEvent::SpeedUp);
                i += 1;
            }
            b'-' | b'_' => {
                out.push(InputEvent::SpeedDown);
                i += 1;
            }
            b'0' => {
                out.push(InputEvent::ResetSpeed);
                i += 1;
            }
            0x1b => {
                if i + 2 < bytes.len() && bytes[i + 1] == b'[' {
                    match bytes[i + 2] {
                        b'A' | b'C' => out.push(InputEvent::SpeedUp),
                        b'B' | b'D' => out.push(InputEvent::SpeedDown),
                        _ => {}
                    }
                    i += 3;
                } else {
                    out.push(InputEvent::Quit);
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_keys_and_escape_arrows() {
        let mut events = Vec::new();
        parse_input_bytes(b" c2\x1b[A\x1b[B\x1b", &mut events);
        assert_eq!(
            events,
            vec![
                InputEvent::TogglePause,
                InputEvent::NextPalette,
                InputEvent::SelectPalette(1),
                InputEvent::SpeedUp,
                InputEvent::SpeedDown,
                InputEvent::Quit,
            ]
        );
    }

    #[test]
    fn parses_ctrl_c_as_quit() {
        let mut events = Vec::new();
        parse_input_bytes(&[0x03], &mut events);
        assert_eq!(events, vec![InputEvent::Quit]);
    }
}
