use std::collections::{HashMap, HashSet, VecDeque};

/// Stable topological order. Invalid dependency trees do not block unrelated
/// plugins. Names are unique before reaching this function.
pub(super) fn load_order(plugins: &[(&str, &[String])]) -> (Vec<usize>, Vec<(usize, String)>) {
    let by_name: HashMap<_, _> = plugins.iter().enumerate().map(|(id, (name, _))| (*name, id)).collect();
    let mut consumers = vec![Vec::new(); plugins.len()];
    let mut remaining = vec![0; plugins.len()];
    let mut errors = HashMap::new();

    for (id, (_, dependencies)) in plugins.iter().enumerate() {
        let mut seen = HashSet::new();
        for dependency in *dependencies {
            if !seen.insert(dependency) {
                continue;
            }

            if let Some(&provider) = by_name.get(dependency.as_str()) {
                consumers[provider].push(id);
                remaining[id] += 1;
            } else {
                errors.insert(id, format!("required plugin '{dependency}' was not found"));
            }
        }
    }

    let mut queue: VecDeque<_> = (0..plugins.len())
        .filter(|&id| remaining[id] == 0 && !errors.contains_key(&id))
        .collect();
    let mut order = Vec::with_capacity(plugins.len());

    while let Some(id) = queue.pop_front() {
        order.push(id);
        for &consumer in &consumers[id] {
            remaining[consumer] -= 1;
            if remaining[consumer] == 0 && !errors.contains_key(&consumer) {
                queue.push_back(consumer);
            }
        }
    }

    let mut failures = Vec::new();
    for (id, count) in remaining.into_iter().enumerate() {
        if let Some(error) = errors.remove(&id) {
            failures.push((id, error));
        } else if count != 0 {
            failures.push((id, "dependency cycle or an unavailable required dependency".into()));
        }
    }

    (order, failures)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_order_and_invalid_trees() {
        let core = vec!["Core".into()];
        let missing = vec!["Missing".into()];
        let a = vec!["A".into()];
        let b = vec!["B".into()];
        let plugins = [
            ("Module", core.as_slice()),
            ("Core", &[][..]),
            ("Broken", missing.as_slice()),
            ("A", b.as_slice()),
            ("B", a.as_slice()),
            ("Independent", &[][..]),
        ];
        let (order, failures) = load_order(&plugins);
        assert_eq!(order, [1, 5, 0]);
        assert_eq!(failures.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [2, 3, 4]);
    }
}
