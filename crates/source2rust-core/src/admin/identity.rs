//! Authentication identities are normalized when a provider inserts or looks them up.
use std::borrow::Cow;

pub(super) fn default_letters() -> [u32; 26] {
    let mut letters = [0; 26];
    for (bit, letter) in b"abcdefghijklmnzopqrst".iter().enumerate() {
        letters[(letter - b'a') as usize] = 1 << bit;
    }
    letters
}

pub(super) fn normalize<'a>(method: &str, identity: &'a str) -> Option<Cow<'a, str>> {
    if identity.is_empty() {
        return None;
    }
    if method != "steam" || identity == "BOT" {
        return Some(Cow::Borrowed(identity));
    }
    let account = if let Some(rest) = identity.strip_prefix("STEAM_") {
        let mut parts = rest.split(':');
        let universe = parts.next()?.parse::<u32>().ok()?;
        let parity = parts.next()?.parse::<u32>().ok()?;
        let half = parts.next()?.parse::<u32>().ok()?;
        if parts.next().is_some() || universe > 4 || parity > 1 {
            return None;
        }
        half.checked_mul(2)?.checked_add(parity)?
    } else if let Some(rest) = identity.strip_prefix("[U:").and_then(|value| value.strip_suffix(']')) {
        let (universe, account) = rest.split_once(':')?;
        if !(1..=4).contains(&universe.parse::<u32>().ok()?) {
            return None;
        }
        account.parse::<u32>().ok()?
    } else {
        let value = identity.parse::<u64>().ok()?;
        if !(1..=4).contains(&(value >> 56)) || (value >> 52) & 15 != 1 || (value >> 32) & 0xfffff > 4 {
            return None;
        }
        value as u32
    };
    if account == 0 {
        return None;
    }
    Some(Cow::Owned(account.to_string()))
}
