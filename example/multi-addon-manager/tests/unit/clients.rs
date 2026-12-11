use super::*;

#[test]
fn settled_signon_only_skips_the_same_connection_on_the_same_map() {
    let player = Peer {
        steam_id: 42,
        tv_server: None,
    };
    let viewer = Peer {
        tv_server: Some(27020),
        ..player
    };
    CLIENTS.with_borrow_mut(|clients| {
        clients.insert(
            player,
            Client {
                connection: Some(11),
                settled: true,
                ..Default::default()
            },
        );
    });
    assert!(is_settled(player, 11));
    assert!(!is_settled(player, 12));
    assert!(!is_settled(viewer, 11));
    new_map();
    assert!(!is_settled(player, 11));
    CLIENTS.with_borrow_mut(|clients| clients.remove(&player));
}

#[test]
fn reply_then_signon_needs_one_reconnect_for_two_items() {
    let [first, second] = [1, 2].map(|id| NonZeroU64::new(id).unwrap());
    let required = [first, second];
    let now = Instant::now();
    let interval = Duration::from_secs(10);
    let mut client = Client::default();

    client.open(100, now, interval);
    for _ in 0..3 {
        let (reply, item) = client.reply_addons("", &required);
        assert_eq!(reply, "1");
        client.reply_item = item.map(|id| (id, now));
        client.open(100, now, interval);
    }

    client.accept_reply(now, interval);
    assert_eq!(client.select(&required, None, true), Some(second));
    client.offered = Some((second, now));
    client.disconnected = Some(now);

    for connection in [101, 102] {
        client.open(connection, now, interval);
        assert_eq!(client.reply_addons("", &required), ("1,2".into(), None));
        assert_eq!(client.select(&required, None, true), None);
    }
}

#[test]
fn the_native_addon_list_has_priority_and_keeps_its_order() {
    let required = [7, 42].map(|id| NonZeroU64::new(id).unwrap());
    let mut client = Client::default();

    assert_eq!(client.reply_addons("official,42", &required), ("official,42".into(), None));
    client.completed.extend(required);
    assert_eq!(client.reply_addons("official,42", &required), ("official,42,7".into(), None));
}

#[test]
fn an_unfinished_reply_does_not_skip_an_item_on_another_connection() {
    let first = NonZeroU64::new(1).unwrap();
    let now = Instant::now();
    let interval = Duration::from_secs(10);
    let mut client = Client::default();

    client.open(1, now, interval);
    client.reply_item = Some((first, now));
    client.open(2, now, interval);
    client.accept_reply(now, interval);
    assert_eq!(client.select(&[first], None, true), Some(first));
}

#[test]
fn repeated_signon_does_not_restart_a_finished_list() {
    let addon = NonZeroU64::new(1).unwrap();
    let now = Instant::now();
    let interval = Duration::from_secs(10);
    let mut client = Client::default();

    client.open(100, now, interval);
    assert_eq!(client.select(&[addon], None, false), Some(addon));
    client.offered = Some((addon, now));
    client.open(101, now, interval);
    assert!(client.select(&[addon], None, false).is_none());
    client.open(101, now, interval);
    assert!(client.select(&[addon], None, false).is_none());

    client.open(102, now, interval);
    assert_eq!(client.select(&[addon], None, false), Some(addon));
}

#[test]
fn signon_ends_the_native_map_timeout_before_offering_an_extra() {
    let [map, extra] = [1, 2].map(|n| NonZeroU64::new(n).unwrap());
    let mut client = Client {
        waiting_since: Some(Instant::now()),
        ..Client::default()
    };
    assert_eq!(client.select(&[map, extra], Some(map), true), Some(extra));
    assert!(client.waiting_since.is_none());
}

#[test]
fn only_a_timely_reconnect_advances_the_offer() {
    let id = NonZeroU64::new(42).unwrap();
    let sent = Instant::now();
    let disconnected = sent + Duration::from_secs(5);
    let interval = Duration::from_secs(10);

    for (delay, accepted) in [(10, true), (11, false)] {
        let mut client = Client {
            offered: Some((id, sent)),
            disconnected: Some(disconnected),
            ..Client::default()
        };
        client.open(1, disconnected + Duration::from_secs(delay), interval);

        assert_eq!(client.completed.contains(&id), accepted);
        assert!(client.offered.is_none());
    }
}

#[test]
fn each_reconnect_advances_one_addon_and_the_last_one_allows_entry() {
    let [map, first, second] = [1, 2, 3].map(|id| NonZeroU64::new(id).unwrap());
    let required = [map, first, first, second];
    let now = Instant::now();
    let mut client = Client::default();

    for expected in [first, second] {
        let next = client.next_addon(&required, Some(map));
        assert_eq!(next, Some(expected));

        client.offered = Some((expected, now));
        client.disconnected = Some(now);
        client.open(expected.get() as u32, now, Duration::from_secs(10));
    }

    assert_eq!(client.next_addon(&required, Some(map)), None);
}

#[test]
fn repeated_signon_preserves_the_first_offer_deadline() {
    let now = Instant::now();
    let mut client = Client {
        waiting_since: Some(now),
        ..Client::default()
    };
    let interval = Duration::from_secs(10);
    client.accept_reply(now + interval, interval);
    assert_eq!(client.waiting_since, Some(now));
    client.reply_item = Some((NonZeroU64::new(1).unwrap(), now));
    client.accept_reply(now + interval, interval);
    assert_eq!(client.waiting_since, None);
}

#[test]
fn a_late_second_download_retries_only_the_second_item() {
    let [first, second] = [1, 2].map(|id| NonZeroU64::new(id).unwrap());
    let left = Instant::now();
    let returned = left + Duration::from_secs(25);
    let interval = Duration::from_secs(10);
    let mut client = Client {
        completed: BTreeSet::from([first]),
        offered: Some((second, left)),
        disconnected: Some(left),
        ..Client::default()
    };

    assert!(client.cache_deadline(false, Duration::ZERO, interval).is_none());

    client.open(7, returned, interval);
    assert_eq!(client.next_addon(&[first, second], None), Some(second));
}

#[test]
fn cache_lifetime_and_reconnect_deadline_use_their_own_settings() {
    let now = Instant::now();
    let mut client = Client {
        offered: Some((NonZeroU64::new(42).unwrap(), now)),
        disconnected: Some(now),
        ..Client::default()
    };
    let age = now + Duration::from_secs(5);

    let expired = |client: &Client, lifetime| {
        client
            .cache_deadline(true, lifetime, Duration::from_secs(10))
            .is_some_and(|at| age >= at)
    };
    assert!(!expired(&client, Duration::ZERO));
    assert!(expired(&client, Duration::from_secs(1)));
    client.offered = None;
    assert_eq!(client.cache_deadline(false, Duration::ZERO, Duration::from_secs(10)), Some(now));
}
