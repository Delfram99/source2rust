use crate::{emit, kv1};

#[test]
fn parses_fields_and_rejects_truncated_input() {
    let input = r#"events { test { "local" "1" userid player_pawn /* field */ amount long } }"#;
    let events = kv1::parse(input).unwrap();

    assert_eq!(events["test"].fields.len(), 2);
    assert_eq!(events["test"].fields["userid"].kind, "player_pawn");
    assert!(kv1::parse(&input[..input.len() - 1]).is_err());
    assert!(kv1::parse("events { event { key \"broken }").is_err());
    assert!(kv1::parse("events { /*").is_err());
}

#[test]
fn preserves_player_kinds_and_reserved_fields() {
    let events = kv1::parse("events { sample { pawn player_pawn userid player_controller_and_pawn type int } }").unwrap();
    let output = emit::generate(&events).unwrap();

    assert!(output.contains("pub pawn: Option<CCSPlayerPawn>"));
    assert!(output.contains("pub userid: Option<CCSPlayerController>"));
    assert!(output.contains("pub userid_pawn: Option<CCSPlayerPawn>"));
    assert!(output.contains("pub r#type: i32"));
    assert!(output.contains("let r#type: i32 = event.r#type;"));
    assert!(emit::field_type("unknown").is_err());

    let duplicate = kv1::parse("events { sample { userid player_controller_and_pawn userid_pawn int } }").unwrap();
    assert!(emit::generate(&duplicate).is_err());
}

#[test]
fn associates_descriptions_with_the_correct_definition() {
    let events = kv1::parse(
        r#"
        // File header must not become an event description.
        events {
            // A player earned an achievement.
            achievement_earned {
                player player_controller // entindex of the player
                achievement short /* achievement ID */
                text string // literal // stays in a quoted value below
                quoted "string//not a comment"
            }
            empty // Notification without payload
            {}
            // unrelated section

            undocumented {}
        } // trailing file comment
    "#,
    )
    .unwrap();
    let event = &events["achievement_earned"];

    assert_eq!(event.description, "A player earned an achievement.");
    assert_eq!(event.fields["achievement"].description, "achievement ID");
    assert_eq!(event.fields["player"].description, "entindex of the player");
    assert_eq!(event.fields["quoted"].kind, "string//not a comment");
    assert!(event.fields["quoted"].description.is_empty());
    assert_eq!(events["empty"].description, "Notification without payload");
    assert!(events["undocumented"].description.is_empty());
}

#[test]
fn merges_extensions_without_attaching_stale_type_descriptions() {
    let mut base = kv1::parse("events { sample { id short // Numeric identifier\n text string // Display text\n } }").unwrap();
    let extension = kv1::parse("events { sample { id player_controller text string } }").unwrap();

    for (name, event) in extension {
        base.entry(name).or_default().merge(event);
    }

    assert_eq!(base["sample"].fields["id"].kind, "player_controller");
    assert!(base["sample"].fields["id"].description.is_empty());
    assert_eq!(base["sample"].fields["text"].description, "Display text");
}

#[test]
fn renders_typed_usage_and_semantics_without_treating_comments_as_markdown() {
    let events = kv1::parse(
        r#"events {
        achievement_earned {
            player player_controller // entindex of the player
            achievement short // achievement ID
        }
        sample {
            text string // <script> [link](url) `code` *text*
        }
        empty {}
    }"#,
    )
    .unwrap();
    let output = emit::generate(&events).unwrap();

    assert_eq!(output.matches("/// # Handle this event").count(), 3);
    assert!(output.contains("fn on_achievement_earned(event: AchievementEarnedEvent)"));
    assert!(output.contains("let achievement: i32 = event.achievement;"));
    assert!(output.contains("if let Some(player) = &event.player"));
    assert!(output.contains("Player who earned the achievement."));
    assert!(output.contains("Identifier of the achievement"));
    assert!(output.contains("not a numeric user ID or slot"));
    assert!(output.contains("signed 16-bit payload"));
    assert!(output.contains("This notification has no declared payload fields."));

    let empty = emit::generate(&kv1::parse("events { empty {} }").unwrap()).unwrap();
    assert!(!empty.contains("Fields below"));
    assert!(output.contains(r"\<script\> \[link\](url) \`code\` \*text\*"));
}
