use super::CommandInfo;
use crate::admin::{self, AdminFlags};
use crate::console::{Message, send_chat};
use crate::players::{self, Player};
use crate::{convars::ConVar, expect_api};

const ADMIN: AdminFlags = AdminFlags::GENERIC.union(AdminFlags::ROOT);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visibility {
    Hidden,
    Anonymous,
    Named,
}

fn visibility(mask: i32, flags: AdminFlags) -> Visibility {
    let (anonymous, named) = if flags.intersects(ADMIN) { (4, 8) } else { (1, 2) };

    if mask & named != 0 || (mask & 16 != 0 && flags.contains(AdminFlags::ROOT)) {
        Visibility::Named
    } else if mask & anonymous != 0 {
        Visibility::Anonymous
    } else {
        Visibility::Hidden
    }
}

impl CommandInfo<'_> {
    /// Confirms the action to the caller and announces it according to `rs_show_activity`.
    /// Players receive chat even for client-console commands. The server receives a console reply.
    /// Translations use each recipient's language. Omit the actor's name from the message.
    ///
    /// Add 1/2 for anonymous/named announcements to regular players, 4/8 for admins,
    /// and 16 to reveal names to root. The default is 13. Zero confirms only to the caller.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use source2rust_cs2::commands::CommandInfo;
    ///
    /// fn announce_restart(command: &CommandInfo) {
    ///     command.show_activity("Restarted the round.");
    /// }
    /// ```
    #[track_caller]
    pub fn show_activity<'m>(&self, message: impl Into<Message<'m>>) {
        let message = message.into();
        let slot = self.caller_slot();
        let actor = if slot == -1 {
            None
        } else {
            let Some(player) = self.caller().filter(Player::is_connected) else {
                return;
            };
            Some(player)
        };

        let mask = ConVar::find("rs_show_activity").map_or(0, ConVar::get_i32) & 0x1f;
        // Sending the confirmation can run a message hook that disconnects the actor.
        let name = actor.as_ref().filter(|_| mask & (2 | 8 | 16) != 0).map(|player| {
            let mut name = player.player_name();
            name.retain(|ch| !ch.is_control());
            name
        });
        let role = match &actor {
            Some(player) if mask & (1 | 4) != 0 && !admin::get_flags(player).intersects(ADMIN) => "PLAYER",
            _ => "ADMIN",
        };

        message.with_text(slot, |text| {
            if slot == -1 {
                self.reply(text);
            } else {
                expect_api(send_chat(slot, None, text), "show_activity");
            }
        });
        if mask == 0 {
            return;
        }

        for recipient in players::iter() {
            if recipient.slot() == slot || !recipient.is_in_game() || recipient.is_fake_client() {
                continue;
            }

            let label = match visibility(mask, admin::get_flags(&recipient)) {
                Visibility::Hidden => continue,
                Visibility::Anonymous => role,
                Visibility::Named => name.as_deref().unwrap_or("Console"),
            };

            message.with_text(recipient.slot(), |text| {
                expect_api(send_chat(recipient.slot(), Some(label), text), "show_activity")
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Visibility::{Anonymous, Hidden, Named};

    #[test]
    fn visibility_matches_each_activity_mask_for_players_admins_and_root() {
        let modes = [Hidden, Anonymous, Named, Named];
        for mask in (0..32).chain([32, 45, -1, i32::MIN, i32::MAX]) {
            let player = modes[(mask & 3) as usize];
            let admin = modes[((mask >> 2) & 3) as usize];
            let root = if mask & 16 != 0 { Named } else { admin };

            assert_eq!(visibility(mask, AdminFlags::empty()), player);
            assert_eq!(visibility(mask, AdminFlags::KICK), player);
            assert_eq!(visibility(mask, AdminFlags::GENERIC), admin);
            assert_eq!(visibility(mask, AdminFlags::ROOT), root);
        }
    }
}
