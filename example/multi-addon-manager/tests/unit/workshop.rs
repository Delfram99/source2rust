use super::*;

#[test]
fn deferred_requests_wait_for_confirmed_login_and_resume_once_in_order() {
    let ids = [42, 7].map(|n| NonZeroU64::new(n).unwrap());
    for id in ids {
        DOWNLOADS.with_borrow_mut(|state| state.defer(id));
    }
    assert!(take_deferred(|| queued_login_ready(Ok(false))).is_empty());
    assert!(take_deferred(|| queued_login_ready(Err("unavailable".into()))).is_empty());
    assert_eq!(take_deferred(|| queued_login_ready(Ok(true))), ids);
    assert!(take_deferred(|| panic!("empty queue queried Steam")).is_empty());
}

#[test]
fn losing_login_does_not_queue_a_second_copy_of_an_active_transfer() {
    let id = NonZeroU64::new(42).unwrap();
    let mut downloads = Downloads::default();
    downloads.pending.push(id);
    assert_eq!(downloads.defer(id), Request::AlreadyPending);
    assert!(downloads.deferred.is_empty());
    downloads.pending.clear();
    assert_eq!(downloads.defer(id), Request::WaitingForLogin);
    assert_eq!(downloads.defer(id), Request::AlreadyPending);
    assert_eq!(downloads.deferred, [id]);
}

#[test]
fn progress_follows_request_order_even_when_a_later_download_finishes_first() {
    let [first, second, third] = [30, 10, 20].map(|id| NonZeroU64::new(id).unwrap());
    let mut queue = Vec::new();
    for id in [first, second, third] {
        assert!(enqueue(&mut queue, id));
    }
    assert!(!enqueue(&mut queue, first));
    assert!(remove(&mut queue, second));
    assert_eq!(queue, [first, third]);
}

#[test]
fn rejected_request_can_be_retried() {
    let id = NonZeroU64::new(42).unwrap();

    assert!(track_request(id, || Err("offline".into())).is_err());
    assert_eq!(track_request(id, || Ok(())).unwrap(), Request::Started);
    assert_eq!(take_pending(CS2_APP_ID, id.get()), Some(id));
}

#[test]
fn only_the_matching_completion_releases_a_pending_request() {
    let id = NonZeroU64::new(42).unwrap();

    track_request(id, || Ok(())).unwrap();

    assert_eq!(take_pending(1, id.get()), None);
    assert_eq!(take_pending(CS2_APP_ID, 43), None);

    let duplicate = track_request(id, || panic!("duplicate request reached Steam")).unwrap();

    assert_eq!(duplicate, Request::AlreadyPending);
    assert_eq!(take_pending(CS2_APP_ID, id.get()), Some(id));
    assert_eq!(take_pending(CS2_APP_ID, id.get()), None);
}

#[test]
fn result_can_arrive_during_the_native_call() {
    let id = NonZeroU64::new(42).unwrap();

    track_request(id, || {
        assert_eq!(take_pending(CS2_APP_ID, id.get()), Some(id));
        Ok(())
    })
    .unwrap();

    assert_eq!(take_pending(CS2_APP_ID, id.get()), None);
}
