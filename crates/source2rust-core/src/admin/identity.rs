//! Authentication identities are normalized when a provider inserts or looks them up.

use std::borrow::Cow;

pub(super) fn normalize<'a>(method: &str, identity: &'a str) -> Option<Cow<'a, str>> {
    if identity.is_empty() {
        return None;
    }

    if method != "steam" || identity == "BOT" {
        return Some(Cow::Borrowed(identity));
    }

    let account = if let Some(fields) = identity.strip_prefix("STEAM_") {
        parse_steam2(fields)?
    } else if let Some(fields) = identity.strip_prefix("[U:").and_then(|value| value.strip_suffix(']')) {
        parse_steam3(fields)?
    } else {
        parse_steam64(identity)?
    };

    if account == 0 {
        return None;
    }

    Some(Cow::Owned(account.to_string()))
}

fn parse_steam2(fields: &str) -> Option<u32> {
    let mut parts = fields.split(':');
    let universe = parts.next()?.parse::<u32>().ok()?;
    let parity = parts.next()?.parse::<u32>().ok()?;
    let half = parts.next()?.parse::<u32>().ok()?;

    if parts.next().is_some() || universe > 4 || parity > 1 {
        return None;
    }

    half.checked_mul(2)?.checked_add(parity)
}

fn parse_steam3(fields: &str) -> Option<u32> {
    let (universe, account) = fields.split_once(':')?;
    let universe = universe.parse::<u32>().ok()?;

    if !(1..=4).contains(&universe) {
        return None;
    }

    account.parse().ok()
}

fn parse_steam64(identity: &str) -> Option<u32> {
    let value = identity.parse::<u64>().ok()?;
    let universe = value >> 56;
    let account_type = (value >> 52) & 0x0f;
    let instance = (value >> 32) & 0x000f_ffff;

    if !(1..=4).contains(&universe) || account_type != 1 || instance > 4 {
        return None;
    }

    Some(value as u32)
}
