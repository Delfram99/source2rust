use super::*;

#[test]
fn only_first_installs_still_required_by_the_config_reload_once() {
    let [a, b, optional] = [41, 42, 43].map(|n| NonZeroU64::new(n).unwrap());
    let mut plan = Refresh {
        waiting: [a, b].into(),
        ..Refresh::default()
    };
    assert!(!plan.complete(optional, true));
    assert!(!plan.complete(a, true));
    assert!(plan.take_installed().is_empty());
    assert!(plan.complete(b, true));

    plan.request(vec![a, optional]);
    assert!(plan.take_installed().is_empty());
    plan.desired.take();
    assert_eq!(plan.take_installed(), [a].into());
    assert!(plan.take_installed().is_empty());
}

#[test]
fn failed_or_removed_downloads_do_not_reload_the_map() {
    let [a, b] = [41, 42].map(|n| NonZeroU64::new(n).unwrap());
    let mut plan = Refresh {
        waiting: [a, b].into(),
        ..Refresh::default()
    };
    plan.request(vec![b]);
    plan.desired.take();
    assert!(!plan.complete(a, true));
    assert!(!plan.complete(b, false));
    assert!(plan.take_installed().is_empty());
}
