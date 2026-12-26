//! AURORA-T-0019: the components take their padding, their gap and their
//! font size from tokens, and each token has the size of before as its
//! default.
//!
//! The stylesheet is the subject, so the tests read the CSS text.

use aurora_leptos::{COMPONENTS_CSS, TOKENS_CSS};

/// The components of the task. A rule whose selector names one of them is
/// in scope.
const COMPONENTS: &[&str] = &[
    ".cl-btn",
    ".cl-input",
    ".cl-pill",
    ".cl-chip",
    ".cl-panel",
    ".cl-card",
    ".cl-navlink",
    ".cl-table",
    ".cl-tabs",
    ".cl-menu",
    ".cl-page-header",
    ".cl-modal",
    ".cl-appshell",
];

/// The declarations that stay fixed, with the reason.
const FIXED: &[(&str, &str)] = &[
    // The overlay places the dialog on the screen; it is not density.
    (".cl-modal-overlay", "padding"),
    // The room for the button inside the field (the password toggle).
    (".cl-input-wrap .cl-input", "padding-right"),
    // The pager is not a component of the task.
    (".cl-input.cl-pager__select", "padding-left"),
];

/// The stylesheet with no comments.
fn bare(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find("*/")
            .map_or("", |end| &rest[start + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// Each rule of the stylesheet: its selector on one line, and its body.
/// An at-rule with rules inside gives its inner rules.
fn rules(css: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut selector = String::new();
    let mut body = String::new();
    let mut in_body = false;
    for ch in css.chars() {
        match ch {
            '{' if !in_body && selector.trim_start().starts_with('@') => selector.clear(),
            '{' => in_body = true,
            '}' if in_body => {
                let line = selector.split_whitespace().collect::<Vec<_>>().join(" ");
                out.push((line, std::mem::take(&mut body)));
                selector.clear();
                in_body = false;
            }
            '}' => selector.clear(),
            _ if in_body => body.push(ch),
            _ => selector.push(ch),
        }
    }
    out
}

/// The value has a fixed length: a number with a unit, outside `var()`.
fn has_fixed_length(value: &str) -> bool {
    let mut depth = 0usize;
    let chars: Vec<char> = value.chars().collect();
    for (i, ch) in chars.iter().enumerate() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '1'..='9' if depth == 0 => {
                let rest: String = chars[i..].iter().collect();
                let unit = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
                if ["px", "rem", "em"].iter().any(|u| unit.starts_with(u)) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn in_scope(selector: &str) -> bool {
    COMPONENTS.iter().any(|component| {
        selector.match_indices(component).any(|(at, _)| {
            let next = selector[at + component.len()..].chars().next();
            // `.cl-btn` and `.cl-btn--xs`, not `.cl-button`.
            !next.is_some_and(|c| c.is_ascii_alphanumeric())
        })
    })
}

fn is_size(property: &str) -> bool {
    property == "gap" || property == "font-size" || property.starts_with("padding")
}

#[test]
fn the_components_of_the_task_have_no_fixed_padding_gap_or_font_size() {
    let css = bare(COMPONENTS_CSS);
    let mut fixed = Vec::new();
    for (selector, body) in rules(&css) {
        if !in_scope(&selector) {
            continue;
        }
        for declaration in body.split(';') {
            let Some((property, value)) = declaration.split_once(':') else {
                continue;
            };
            let property = property.trim();
            let allowed = FIXED
                .iter()
                .any(|(s, p)| selector.split(',').any(|one| one.trim() == *s) && *p == property);
            if is_size(property) && has_fixed_length(value) && !allowed {
                fixed.push(format!("{selector} {{ {property}:{value} }}"));
            }
        }
    }
    assert!(fixed.is_empty(), "fixed sizes:\n{}", fixed.join("\n"));
}

/// The name and the value of each `--pad-`, `--gap-` and `--fs-` token.
fn size_tokens() -> Vec<(String, String)> {
    bare(TOKENS_CSS)
        .split(';')
        .filter_map(|declaration| {
            let (name, value) = declaration.trim().split_once(':')?;
            let name = name.trim().strip_prefix("--")?;
            ["pad-", "gap-", "fs-"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
                .then(|| (name.to_string(), value.trim().to_string()))
        })
        .collect()
}

#[test]
fn each_size_token_of_a_component_is_defined() {
    let defined: Vec<String> = size_tokens().into_iter().map(|(name, _)| name).collect();
    let css = bare(COMPONENTS_CSS);
    let mut missing = Vec::new();
    for (at, _) in css.match_indices("var(--") {
        let name: String = css[at + 6..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        let is_size = ["pad-", "gap-", "fs-"].iter().any(|p| name.starts_with(p));
        if is_size && !defined.contains(&name) && !missing.contains(&name) {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "no definition for: {missing:?}");
}

#[test]
fn a_default_is_the_size_of_before() {
    let tokens = size_tokens();
    let value = |name: &str| {
        tokens
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
            .unwrap_or_else(|| panic!("no token --{name}"))
    };
    // A sample of each kind; the sizes are those of 0.7.2.
    for (name, before) in [
        ("fs-2xs", "10.5px"),
        ("fs-pill", "var(--fs-2xs)"),
        ("fs-navlink", "13px"),
        ("fs-page-title", "22px"),
        ("pad-btn-x", "18px"),
        ("pad-input-x", "12px"),
        ("pad-pill", "2px 8px"),
        ("pad-panel", "16px 18px"),
        ("pad-card", "14px 16px"),
        ("pad-table-cell-y", "9px"),
        ("pad-shell-main", "22px 28px"),
        ("gap-btn", "8px"),
        ("gap-tabs", "16px"),
        ("gap-navlink", "10px"),
    ] {
        assert_eq!(value(name), before, "--{name}");
    }
}
