use std::fmt::Write;

use crate::{
    Result,
    kv1::{Event, Field},
};

// Definition comments are data, not Markdown. Escape them before embedding in rustdoc.
fn prose(value: &str) -> String {
    let value = value
        .split_whitespace()
        .map(|word| match word {
            "singals" => "signals",
            "reson" => "reason",
            "hostame," => "hostname,",
            _ => word,
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut result = String::new();

    for (index, ch) in value.chars().enumerate() {
        if "\\`*_[]<>#|".contains(ch) {
            result.push('\\');
        }

        if index == 0 {
            result.extend(ch.to_uppercase());
        } else {
            result.push(ch);
        }
    }

    if !result.is_empty() && !result.ends_with(['.', '?', '!']) {
        result.push('.');
    }

    result
}

pub fn event(out: &mut String, name: &str, class: &str, event: &Event) -> Result<()> {
    writeln!(out, "/// Typed snapshot of the `{name}` engine event.\n///")?;

    // This is a file-format note, not a description of player_death.
    if name == "achievement_earned" {
        writeln!(out, "/// Reports an achievement awarded to a player.\n///")?;
    } else if name == "player_death" {
        writeln!(
            out,
            "/// Reports a player's death, including the attacker, weapon and kill details.\n///"
        )?;
    } else if !event.description.is_empty() && !event.description.contains("name may be 32 characters") {
        writeln!(out, "/// {}\n///", prose(&event.description))?;
    }

    writeln!(
        out,
        "/// # Handle this event\n///\n/// ```no_run\n/// use source2rust_cs2::prelude::*;\n///\n/// #[game_event_handler]\n/// fn on_{}(event: {class}) {{",
        heck::AsSnakeCase(name)
    )?;

    // Show typed field access without assuming that every event references a player.
    let player = ["userid", "player", "attacker", "victim"].into_iter().find(|key| {
        event
            .fields
            .get(*key)
            .is_some_and(|field| matches!(field.kind.as_str(), "player_controller" | "player_controller_and_pawn"))
    });
    if let Some(player) = player {
        writeln!(
            out,
            "///     if let Some(player) = &event.{} {{\n///         info!(\"{name}: {player} slot {{}}\", player.slot());\n///     }}",
            super::emit::identifier(player)
        )?;
    }

    let value = event.fields.iter().find(|(_, field)| {
        matches!(
            field.kind.as_str(),
            "bool" | "byte" | "short" | "long" | "int" | "uint64" | "float" | "string"
        )
    });
    if let Some((key, field)) = value {
        let ident = super::emit::identifier(key);
        let (ty, _) = super::emit::field_type(&field.kind)?;
        writeln!(
            out,
            "///     let {ident}: {ty} = event.{ident};\n///     info!(\"{name}: {key} = {{:?}}\", {ident});"
        )?;
    } else if player.is_none() {
        writeln!(out, "///     info!(\"{name}: {{event:?}}\");")?;
    }
    writeln!(
        out,
        "/// }}\n/// ```\n///\n/// The attribute registers a Post hook when [`plugin!`](crate::plugin) loads the plugin.\n/// A definition does not guarantee that this event is emitted by a dedicated CS2 server;\n/// the engine files also contain client-only and legacy notifications.\n///\n/// # Payload\n///"
    )?;
    if event.fields.is_empty() {
        writeln!(
            out,
            "/// This notification has no declared payload fields.\n/// See the [event guide](crate::events) for hook registration, dispatch and lifetimes."
        )?;
        return Ok(());
    }

    writeln!(
        out,
        "/// Fields below show the Rust type, engine key and declared engine type. Integer\n/// payloads retain the engine's numeric values; they are not automatically converted\n/// to enums. Player/entity fields resolve to typed wrappers and may be `None`.\n///\n/// Values are copied when the handler runs. Changing this struct does not modify\n/// the live event; use [`GameEventInfo`](crate::events::GameEventInfo) in a Pre hook.\n/// See the [event guide](crate::events) for modification, ownership and callback lifetimes."
    )?;

    Ok(())
}

pub fn field(out: &mut String, event: &str, key: &str, field: &Field) -> Result<()> {
    let kind = field.kind.as_str();
    let reference = matches!(kind, "player_controller" | "player_controller_and_pawn" | "player_pawn" | "ehandle");
    let description = match (event, key) {
        ("achievement_earned" | "achievement_earned_local" | "achievement_event" | "achievement_info_loaded", "achievement") => {
            "Identifier of the achievement reported by the event.".to_owned()
        }
        ("achievement_earned", "player") => "Player who earned the achievement.".to_owned(),
        ("player_death", "userid") => "Player who died.".to_owned(),
        ("player_death", "distance") => "Distance from the attacker to the victim, in meters.".to_owned(),
        ("player_team", "silent") => "Whether the team-change announcement is suppressed.".to_owned(),
        (_, _) if reference && is_legacy_identifier_description(&field.description) => match kind {
            "player_pawn" => "Player pawn referenced by this event.".to_owned(),
            "ehandle" => "Entity referenced by this event.".to_owned(),
            _ => "Player referenced by this event.".to_owned(),
        },
        _ if reference && field.description.starts_with("player index ") => {
            prose(&field.description.replacen("player index ", "Player ", 1))
        }
        _ if !field.description.is_empty() => prose(&field.description),
        _ => match kind {
            "player_controller" | "player_controller_and_pawn" => "Player referenced by this event.".to_owned(),
            "player_pawn" => "Player pawn referenced by this event.".to_owned(),
            "ehandle" => "Entity referenced by this event.".to_owned(),
            "string" => "Owned text copied from the event payload.".to_owned(),
            "bool" => "Boolean flag supplied by the event.".to_owned(),
            "float" => "Floating-point value supplied by the event.".to_owned(),
            "local" | "none" | "ptr" => "Opaque pointer supplied by the engine.".to_owned(),
            _ => "Numeric value supplied by the event.".to_owned(),
        },
    };

    writeln!(
        out,
        "    /// {description}\n    ///\n    /// Engine key: `{key}`. Declared type: `{kind}`."
    )?;

    match kind {
        "byte" => writeln!(
            out,
            "    /// The engine declares an unsigned 8-bit payload; the integer getter exposes it as `i32`. No enum conversion is applied."
        )?,
        "short" => writeln!(
            out,
            "    /// The engine declares a signed 16-bit payload; the integer getter exposes it as `i32`. No enum conversion is applied."
        )?,
        "player_controller" | "player_controller_and_pawn" => writeln!(
            out,
            "    /// Resolves to [`CCSPlayerController`](crate::CCSPlayerController), not a numeric user ID or slot.\n    /// `None` if no valid controller can be resolved. Check the option before accessing the player."
        )?,
        "player_pawn" => writeln!(
            out,
            "    /// Resolves to [`CCSPlayerPawn`](crate::schema::wrappers::CCSPlayerPawn), not a controller.\n    /// `None` if the pawn cannot be resolved; it may change on respawn."
        )?,
        "ehandle" => writeln!(
            out,
            "    /// Resolves an entity handle to [`CBaseEntity`](crate::schema::wrappers::CBaseEntity).\n    /// `None` for an invalid, stale or unresolved handle."
        )?,
        "local" | "none" | "ptr" => writeln!(
            out,
            "    /// Borrowed address: copying the snapshot does not extend its lifetime.\n    /// Do not dereference it without a separately verified pointee type and lifetime."
        )?,
        _ => {}
    }

    let clarified = matches!(
        (event, key),
        ("player_team", "silent")
            | (
                "achievement_earned" | "achievement_earned_local" | "achievement_event" | "achievement_info_loaded",
                "achievement"
            )
    );
    if field.description.is_empty() && !clarified && !reference && !matches!(kind, "local" | "none" | "ptr") {
        writeln!(
            out,
            "    /// The definition provides no further description or value constraints for this field."
        )?;
    }
    if matches!((event, key), ("player_death" | "player_hurt", "hitgroup")) {
        writeln!(
            out,
            "    /// See [`HitGroup_t`](crate::schema::enums::HitGroup_t) for named hit-group values."
        )?;
    }

    Ok(())
}

fn is_legacy_identifier_description(description: &str) -> bool {
    let description = description.to_ascii_lowercase();
    description.starts_with("user id on server")
        || matches!(
            description.as_str(),
            "entindex of the player" | "player index" | "player" | "user id"
        )
}
