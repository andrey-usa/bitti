//! `bitti lint`: a check that an element isn't there (`expect not --selector
//! "#toast" visible`) also holds on a page that never had it, so a test goes on
//! passing when the id was renamed. [`notes`] names such a check when no step
//! that would fail names the id.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use crate::expect::{Expect, Matcher, Prop, Subject};
use crate::suite::{step_lists, under, Action, Step, Suite};

/// (file, line, id as written) of every such check, in order.
pub fn notes(suites: &[Suite]) -> Vec<(PathBuf, usize, String)> {
    let mut found = Vec::new();
    for s in suites {
        step_lists(s).iter().for_each(|(steps, file)| checks(steps, file, &mut found));
    }
    // Most suites have none, and then the rest costs nothing.
    if found.is_empty() {
        return Vec::new();
    }
    let mut needed = HashSet::new();
    let mut shared = HashSet::new();
    for s in suites {
        need(s, &mut shared, &mut needed);
    }
    found.retain(|(.., word)| !needed.contains(word));
    // `lint one.bt`: the tests beside it may need the id.
    if !found.is_empty() {
        let full = |p: &Path| std::path::absolute(p).unwrap_or(p.to_path_buf());
        let read: HashSet<PathBuf> = suites.iter().map(|s| full(&s.file)).collect();
        let beside: BTreeSet<PathBuf> = suites.iter().flat_map(|s| s.beside()).map(|p| full(&p)).collect();
        for path in beside.difference(&read.iter().cloned().collect()) {
            let Ok(text) = std::fs::read_to_string(path) else { continue };
            let parsed = match path.extension().is_some_and(|e| e == "feature") {
                true => crate::gherkin::parse(path, &text),
                false => crate::suite::parse(path, &text),
            };
            if let Ok(s) = parsed {
                need(&s, &mut shared, &mut needed);
            }
        }
        found.retain(|(.., word)| !needed.contains(word));
    }
    let mut out: Vec<_> = found.into_iter().map(|(file, line, id, _)| (file, line, id)).collect();
    // Every suite has its own copy of the flows it shares.
    out.sort();
    out.dedup();
    out
}

/// Whether a check of an element holds when there is no such element. `None`
/// for a check of something else.
fn holds_without(e: &Expect) -> Option<bool> {
    match &e.subject {
        Subject::Target { prop: Prop::State(s), .. } if s == "hidden" => Some(!e.negate),
        Subject::Target { prop: Prop::Count, .. } => {
            let Ok(n) = e.value.trim().parse::<f64>() else { return Some(false) };
            let none = match e.matcher {
                Matcher::Is => n == 0.0,
                Matcher::Gt => n < 0.0,
                Matcher::Ge => n <= 0.0,
                Matcher::Lt => n > 0.0,
                Matcher::Le => n >= 0.0,
                _ => return Some(false),
            };
            Some(none != e.negate)
        }
        Subject::Target { .. } | Subject::Text { within: Some(_), .. } => Some(e.negate),
        _ => None,
    }
}

/// The checks in `steps` that hold without their element, once for each id.
fn checks(steps: &[Step], file: &Path, out: &mut Vec<(PathBuf, usize, String, String)>) {
    for st in steps {
        if let Action::Expect(e) = &st.action {
            if holds_without(e) == Some(true) {
                if let Subject::Target { flags, .. } | Subject::Text { within: Some(flags), .. } = &e.subject {
                    out.extend(ids(flags).into_iter().map(|(id, word)| (file.to_path_buf(), st.line, id, word)));
                }
            }
        }
        checks(under(&st.action), file, out);
    }
}

/// The ids that a step's flags go by: as written, and the bare word. One with a
/// variable or an escape in it is left out.
fn ids(flags: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for pair in flags.windows(2) {
        match pair[0].as_str() {
            "--testid" if !pair[1].is_empty() && pair[1].chars().all(in_id) => {
                out.push((format!("--testid {}", pair[1]), pair[1].clone()));
            }
            "--selector" => selector_ids(&pair[1], &mut out),
            _ => {}
        }
    }
    out
}

fn selector_ids(selector: &str, out: &mut Vec<(String, String)>) {
    let mut rest = selector;
    while let Some(at) = rest.find(['#', '[', ':']) {
        let part = &rest[at..];
        let mut end = 1;
        if let Some(id) = part.strip_prefix('#') {
            end += id.find(|c| !in_id(c)).unwrap_or(id.len());
            if end > 1 && !part[end..].starts_with(['$', '\\']) {
                out.push((part[..end].to_string(), part[1..end].to_string()));
            }
        } else if part.starts_with('[') {
            end = part.find(']').map_or(part.len(), |i| i + 1);
            if let Some((name, value)) = part[1..end].trim_end_matches(']').split_once('=') {
                let value = value.trim().trim_matches(['"', '\'']);
                let known =
                    ["id", "name", "data-testid", "data-test-id", "data-test", "data-qa"].contains(&name.trim());
                if known && !value.is_empty() && value.chars().all(in_id) {
                    out.push((part[..end].to_string(), value.to_string()));
                }
            }
        } else if part.starts_with(":not(") {
            // `:not(#x)` holds without an #x.
            end = part.find(')').map_or(part.len(), |i| i + 1);
        }
        rest = &part[end..];
    }
}

fn in_id(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// The ids that a suite's tests need: named by a step that fails without them.
/// `shared` keeps the files whose flows were read, since each suite that uses
/// them has a copy.
fn need(suite: &Suite, shared: &mut HashSet<PathBuf>, out: &mut HashSet<String>) {
    let mut seen = HashSet::new();
    for (steps, file) in step_lists(suite) {
        if *file != suite.file {
            if shared.contains(file) {
                continue;
            }
            seen.insert(file.clone());
        }
        needed_by(steps, &mut Vec::new(), out);
    }
    shared.extend(seen);
    // An id that a flow or a data row is given.
    let vars = suite.vars.values().chain(suite.scenarios.iter().flat_map(|s| s.vars.values()));
    out.extend(vars.filter_map(|v| bare(v)));
}

fn bare(word: &str) -> Option<String> {
    let id = word.strip_prefix('#').unwrap_or(word);
    (!id.is_empty() && id.chars().all(in_id)).then(|| id.to_string())
}

/// `unsure`: the ids in the conditions of the `if`s around these steps, which
/// don't run without them.
fn needed_by<'a>(steps: &'a [Step], unsure: &mut Vec<&'a str>, out: &mut HashSet<String>) {
    for st in steps {
        match &st.action {
            Action::Optional(_) => continue,
            Action::Expect(e) if holds_without(e).unwrap_or(e.negate) => continue,
            Action::Command(w) if w.iter().any(|w| w == "--gone") => continue,
            Action::If { steps, .. } => {
                let before = unsure.len();
                unsure.extend(named(&st.text));
                needed_by(steps, unsure, out);
                unsure.truncate(before);
                continue;
            }
            Action::Run { args, .. } => out.extend(args.iter().filter_map(|a| bare(a))),
            _ => {}
        }
        out.extend(named(&st.text).filter(|id| !unsure.contains(id)).map(String::from));
        needed_by(under(&st.action), unsure, out);
    }
}

/// The ids in a step's text: `#id`, `[id="id"]`, `--testid id`, `getElementById('id')`.
fn named(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !in_id(c)).filter(|w| !w.is_empty()).filter(|w| {
        let at = w.as_ptr() as usize - text.as_ptr() as usize;
        let before = text[..at].strip_suffix(['"', '\'']).unwrap_or(&text[..at]);
        before.ends_with(['#', '=']) || before.ends_with("--testid ") || before.ends_with("ById(")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<(usize, String)> {
        let s = crate::suite::parse(Path::new("/nowhere/t.bt"), text).unwrap();
        notes(&[s]).into_iter().map(|(_, line, id)| (line, id)).collect()
    }

    fn noted(steps: &str) -> bool {
        !lines(&format!("scenario \"s\"\n  goto /\n  {steps}\n")).is_empty()
    }

    /// Each of these passes on a page without the id: run once, 2026-12-28.
    #[test]
    fn every_check_that_holds_without_its_element_is_noted() {
        for step in [
            "expect not --selector \"#toast\" visible",
            "expect --selector \"#toast\" hidden",
            "expect not --selector \"#toast\" checked",
            "expect not --selector \"#toast\" text contains Error",
            "expect not --selector \"#toast\" attr class contains open",
            "expect --selector \"#toast\" count is 0",
            "expect --selector \"#toast\" count < 1",
            "expect --selector \"#toast\" count <= 3",
            "expect not --selector \"#toast\" count is 1",
            "expect not --selector \"#toast\" count > 0",
            "expect not --testid toast visible",
            "expect no text Error --within --selector \"#toast\"",
            "expect not --selector \"[data-testid='toast'] .x\" visible",
        ] {
            assert!(noted(step), "{step}");
        }
        for step in [
            // Each of these fails without the element, or names no id.
            "expect not --selector \"#toast\" hidden",
            "expect --selector \"#toast\" visible",
            "expect --selector \"#toast\" count is 2",
            "expect not --selector \"#toast\" count is 0",
            "expect --selector \"#toast\" count >= 1",
            "expect text Hi --within --selector \"#toast\"",
            "expect not --selector .toast visible",
            "expect not --selector \"a[href='#toast']\" visible",
            "expect not --selector \"p:not(#toast)\" visible",
            "expect not --selector \"#row-${n}\" visible",
            "expect not --text \"#toast\" visible",
            "expect no text \"#toast\"",
            // A wait checks nothing, and what flashes by can't be seen first.
            "wait --gone \"#toast\"",
        ] {
            assert!(!noted(step), "{step}");
        }
    }

    #[test]
    fn a_step_that_needs_the_id_settles_it() {
        let gone = "expect not --selector \"#toast\" visible";
        for step in [
            "expect --selector \"#toast\" visible",
            "click \"#toast\"",
            "click --selector \"#toast .close\"",
            "click --testid toast",
            "click --selector '[id=\"toast\"]'",
            "expect js \"document.getElementById('toast').hidden\"",
            "expect not --selector \"#toast\" hidden",
            "if expect url contains /shop\n    click \"#toast\"",
        ] {
            assert!(!noted(&format!("{step}\n  {gone}")), "{step}");
        }
        for step in [
            // These pass without it, too.
            "expect not --selector \"#toast\" text is Hi",
            "expect not js \"document.querySelector('#toast')\"",
            "optional click \"#toast\"",
            "if expect --selector \"#toast\" visible\n    click \"#toast\"",
            "wait --gone \"#toast\"",
            // Another id, or no id.
            "click \"#toast-close\"",
            "click --text toast",
        ] {
            assert!(noted(&format!("{step}\n  {gone}")), "{step}");
        }
    }

    #[test]
    fn a_flow_a_data_row_and_another_scenario_count() {
        let gone = "scenario \"s\"\n  goto /\n  expect not --selector \"#toast\" visible\n";
        assert_eq!(lines(gone), [(3, "#toast".to_string())]);
        for more in [
            "scenario \"t\"\n  goto /\n  click \"#toast\"\n",
            "flow close(id)\n  click --selector \"#${id}\"\nscenario \"t\"\n  goto /\n  run close toast\n",
            "flow shows\n  expect --selector \"#toast\" visible\n",
        ] {
            assert_eq!(lines(&format!("{more}{gone}")), [], "{more}");
        }
    }
}
