//! Format a list after its recipient, priority order and cutoff have been decided.
use pr_hygiene::dashboard::{PrOut, Stage};
use std::collections::{HashMap, HashSet};

pub fn stage_label(pr: &PrOut) -> &'static str {
    if pr.stack.is_some() && pr.stage == Stage::Mergeable {
        if pr.engine_state.as_deref() == Some("ready-to-merge") {
            "policy-ready"
        } else {
            "policy verdict unknown"
        }
    } else {
        pr.stage.key()
    }
}

pub fn groups<'a, T>(rows: impl IntoIterator<Item = (&'a PrOut, T)>) -> Vec<Vec<(&'a PrOut, T)>> {
    let mut groups = Vec::new();
    let mut index = HashMap::new();
    for (pr, row) in rows {
        let slot = match pr.stack {
            Some(s) => *index
                .entry((pr.repo.as_str(), s.number))
                .or_insert(groups.len()),
            None => groups.len(),
        };
        if slot == groups.len() {
            groups.push(Vec::new());
        }
        groups[slot].push((pr, row));
    }
    groups
}

pub fn heading<T>(group: &[(&PrOut, T)], compact: bool) -> Option<String> {
    let first = group.first()?.0;
    let stack = first.stack?;
    let mut seen = HashSet::new();
    let mut ready = 0;
    let mut unknown = 0;
    for (p, _) in group {
        if seen.insert(&p.key) {
            let label = stage_label(p);
            ready += usize::from(label == "policy-ready");
            unknown += usize::from(
                p.stage == Stage::Unknown
                    || p.engine_state.is_none()
                    || label == "policy verdict unknown",
            );
        }
    }
    let shown = seen.len();
    let size = stack.size;
    let mut text = format!("{} stack #{} (snapshot) · ", first.repo, stack.number);
    if compact {
        text.push_str(&format!(
            "{shown}/{size} layers · {ready}/{shown} policy-ready"
        ));
    } else {
        text.push_str(&format!(
            "{shown} of {size} layers shown · {ready} of {shown} policy-ready"
        ));
    }
    if stack.closed > 0 {
        text.push_str(&format!(" · {} closed", stack.closed));
    }
    if unknown > 0 {
        text.push_str(&format!(" · {unknown} unknown"));
    }
    Some(text)
}

pub fn layer(pr: &PrOut, text: &str) -> String {
    match pr.stack {
        Some(s) => format!("Layer {} · {text}", s.position),
        None => text.to_owned(),
    }
}

pub fn render(rows: Vec<(&PrOut, String)>) -> Vec<String> {
    let mut result = Vec::new();
    for group in groups(rows) {
        let mut title = heading(&group, false);
        for (pr, text) in group {
            let row = layer(pr, &text);
            result.push(match title.take() {
                Some(title) => format!("{title}\n{row}"),
                None => row,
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
        p.engine_state = None;
        assert_eq!(stage_label(p), "policy verdict unknown");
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
