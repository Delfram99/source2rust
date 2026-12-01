use super::STATE;

pub(super) fn default_letters() -> [u32; 26] {
    let mut letters = [0; 26];
    for (bit, letter) in b"abcdefghijklmnzopqrst".iter().enumerate() {
        letters[(letter - b'a') as usize] = 1 << bit;
    }
    letters
}

pub(crate) fn set_flag_char(flag: u32, letter: u8) -> bool {
    if flag >= 21 || !letter.is_ascii_lowercase() {
        return false;
    }

    STATE.with_borrow_mut(|state| {
        let bit = 1 << flag;
        for value in &mut state.letters {
            if *value == bit {
                *value = 0;
            }
        }

        state.letters[(letter - b'a') as usize] = bit;
    });
    true
}

pub(crate) fn find_flag(letter: u8) -> i32 {
    STATE.with_borrow(|state| {
        let value = letter
            .checked_sub(b'a')
            .and_then(|index| state.letters.get(index as usize))
            .copied()
            .unwrap_or(0);

        if value == 0 { -1 } else { value.trailing_zeros() as i32 }
    })
}

pub(crate) fn flag_char(flag: u32) -> u8 {
    if flag >= 21 {
        return 0;
    }
    STATE.with_borrow(|state| {
        state
            .letters
            .iter()
            .position(|bit| *bit == 1 << flag)
            .map_or(0, |index| b'a' + index as u8)
    })
}

pub(crate) fn read_flags(text: &str) -> (u32, usize) {
    STATE.with_borrow(|state| {
        let mut flags = 0;
        let mut consumed = 0;

        for letter in text.bytes() {
            let bit = letter
                .checked_sub(b'a')
                .and_then(|index| state.letters.get(index as usize))
                .copied()
                .unwrap_or(0);
            if bit == 0 {
                break;
            }

            flags |= bit;
            consumed += 1;
        }

        (flags, consumed)
    })
}
