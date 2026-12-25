use super::*;

/// Inherent implementation of [`WebBridge`].
impl WebBridge {
    /// Maps a browser DOM `KeyboardEvent.key` and `KeyboardEvent.code` to a normalized `euv` [`KeyCode`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Browser DOM `KeyboardEvent.key` string.
    /// - `&str` - Browser DOM physical `KeyboardEvent.code` string.
    ///
    /// # Returns
    ///
    /// - `KeyCode` - Normalized `euv` key code.
    #[must_use]
    pub fn map_browser_key(key: &str, code: &str) -> KeyCode {
        match code {
            WEB_CODE_SPACE => return KeyCode::Space,
            WEB_CODE_ESCAPE => return KeyCode::Escape,
            WEB_CODE_ENTER | WEB_CODE_NUMPAD_ENTER => return KeyCode::Enter,
            WEB_CODE_TAB => return KeyCode::Tab,
            WEB_CODE_SHIFT_LEFT | WEB_CODE_SHIFT_RIGHT => return KeyCode::Character('f'),
            WEB_CODE_DIGIT_1 | WEB_CODE_NUMPAD_1 => return KeyCode::Character('1'),
            WEB_CODE_DIGIT_2 | WEB_CODE_NUMPAD_2 => return KeyCode::Character('2'),
            WEB_CODE_DIGIT_3 | WEB_CODE_NUMPAD_3 => return KeyCode::Character('3'),
            WEB_CODE_DIGIT_4 | WEB_CODE_NUMPAD_4 => return KeyCode::Character('4'),
            WEB_CODE_KEY_A => return KeyCode::Character('a'),
            WEB_CODE_KEY_B => return KeyCode::Character('b'),
            WEB_CODE_KEY_C => return KeyCode::Character('c'),
            WEB_CODE_KEY_E => return KeyCode::Character('e'),
            WEB_CODE_KEY_F => return KeyCode::Character('f'),
            WEB_CODE_KEY_H => return KeyCode::Character('h'),
            WEB_CODE_KEY_M => return KeyCode::Character('m'),
            WEB_CODE_KEY_O => return KeyCode::Character('o'),
            WEB_CODE_KEY_Q => return KeyCode::Character('q'),
            WEB_CODE_KEY_S => return KeyCode::Character('s'),
            WEB_CODE_KEY_V => return KeyCode::Character('v'),
            WEB_CODE_KEY_X => return KeyCode::Character('x'),
            _ => {}
        }
        match key {
            WEB_KEY_SPACE_CHAR | WEB_KEY_SPACEBAR => KeyCode::Space,
            WEB_CODE_ESCAPE | WEB_KEY_ESC_SHORT => KeyCode::Escape,
            WEB_CODE_ENTER => KeyCode::Enter,
            WEB_CODE_TAB => KeyCode::Tab,
            other if other.chars().count() == 1 => other
                .chars()
                .next()
                .map(KeyCode::Character)
                .unwrap_or(KeyCode::Unknown),
            _ => KeyCode::Unknown,
        }
    }
}
