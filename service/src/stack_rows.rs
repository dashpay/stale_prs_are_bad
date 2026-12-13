//! Format a list after its recipient, priority order and cutoff have been decided.
use pr_hygiene::dashboard::{PrOut, Stage};
use std::collections::{HashMap, HashSet};

pub fn stage_label(pr: &PrOut) -> &'static str {
    if pr.stack.is_some() && pr.stage == Stage::Mergeable {
        "policy-ready"
    } else {
        pr.stage.key()
    }
}

pub fn render(rows: Vec<(&PrOut, String)>) -> Vec<String> {
    let mut groups: Vec<Vec<(&PrOut, String)>> = Vec::new();
    let mut index = HashMap::new();
    for (pr, text) in rows {
        let slot = match pr.stack {
            Some(s) => *index
                .entry((pr.repo.as_str(), s.number))
                .or_insert(groups.len()),
            None => groups.len(),
        };
        if slot == groups.len() {
            groups.push(Vec::new());
        }
        groups[slot].push((pr, text));
    }
    let mut result = Vec::new();
    for group in groups {
        let first = group[0].0;
        let Some(stack) = first.stack else {
            result.extend(group.into_iter().map(|(_, text)| text));
            continue;
        };
        let mut seen = HashSet::new();
        let mut ready = 0;
        let mut unknown = 0;
        for (p, _) in &group {
            if seen.insert(&p.key) {
                ready += usize::from(
                    p.stage == Stage::Mergeable
                        && p.engine_state.as_deref() == Some("ready-to-merge"),
                );
                unknown += usize::from(p.stage == Stage::Unknown || p.engine_state.is_none());
            }
        }
        let shown = seen.len();
        let mut heading = format!("{} stack #{} (snapshot) · {shown} of {} layers shown · {ready} of {shown} policy-ready",
            first.repo, stack.number, stack.size);
        if stack.closed > 0 {
            heading.push_str(&format!(" · {} closed", stack.closed));
        }
        if unknown > 0 {
            heading.push_str(&format!(" · {unknown} unknown"));
        }
        for (i, (pr, text)) in group.into_iter().enumerate() {
            let position = pr.stack.unwrap().position;
            let row = format!("Layer {position} · {text}");
            result.push(if i == 0 {
                format!("{heading}\n{row}")
            } else {
                row
            });
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_hygiene::stacks::Stack;

    #[test]
    fn repeated_obligations_keep_each_row_and_count_each_policy_verdict_once() {
        let mut d = crate::testdata::fixture();
        let p = &mut d.prs[0];
        p.stack = Some(Stack {
            number: 10,
            position: 1,
            size: 2,
            closed: 0,
        });
        p.stage = Stage::Mergeable;
        p.engine_state = Some("ready-to-merge".into());
        let rows = render(vec![
            (p, "first obligation".into()),
            (p, "second obligation".into()),
        ]);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].contains("1 of 2 layers shown · 1 of 1 policy-ready"));
        assert!(rows[1].contains("second obligation"));
    }
}
