//! `bitti fix`: put a suggestion from the last run's "nearest on the
//! page" into the step that failed. Every run keeps its failures and their
//! suggestions in `.bitti/last-run.json`; `fix <file>:<line> --use 2`
//! swaps that step's locator flags for the second one, `fix --all` takes
//! each failure's first when it scored `--min` (0.6) or more and the step
//! still checks the same thing (`held`), and plain `fix` lists what there is.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::nearest::{numbers, same_words, CLOSE};
use crate::runner::ScenarioResult;
use crate::suite::tokenize;

const LAST_RUN: &str = ".bitti/last-run.json";

/// A suggestion that is a step to put before the failing one (an
/// `optional click` on what covers its element), not a locator.
pub const BEFORE: &str = "before: ";

/// The flags that say which element a step acts on (`--frame` stays: it
/// says where to look, not what).
const LOCATOR: &[&str] =
    &["--selector", "--text", "--role", "--name", "--label", "--placeholder", "--testid", "--near", "--nth"];

/// Keep the run's failures and their suggestions for `fix`.
pub fn save(results: &[ScenarioResult]) {
    let failures: Vec<Value> = results
        .iter()
        .filter_map(|r| r.failure.as_ref().map(|f| (r, f)))
        .map(|(r, f)| {
            // A flow's step is fixed where it is written.
            let (file, line, text) = f.source.clone().unwrap_or_else(|| (r.file.clone(), f.line, f.text.clone()));
            json!({
                "file": std::path::absolute(&file).unwrap_or(file),
                "scenario_file": std::path::absolute(&r.file).unwrap_or_else(|_| r.file.clone()),
                "scenario": r.name,
                "line": line,
                "text": text,
                "message": f.message,
                "hint": f.hint,
                "screenshot": f.screenshot,
                "nearest": f.nearest.iter().map(|(e, l, p)| json!({"element": e, "locator": l, "p": p})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let _ = std::fs::create_dir_all(".bitti");
    let _ =
        std::fs::write(LAST_RUN, serde_json::to_string_pretty(&json!({ "failures": failures })).unwrap_or_default());
}

/// The scenarios the last run failed, as (absolute file, name): what
/// `run --last-failed` takes. A repeated run's `name #k` is the scenario's
/// name; a file's `(after all)` is no scenario.
pub fn last_failed() -> Vec<(PathBuf, String)> {
    let Some(v) = std::fs::read_to_string(LAST_RUN).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
        return Vec::new();
    };
    v["failures"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let file = PathBuf::from(f["scenario_file"].as_str().or(f["file"].as_str())?);
            let name = f["scenario"].as_str()?;
            let name = match name.rsplit_once(" #") {
                Some((base, k)) if k.chars().all(|c| c.is_ascii_digit()) && !k.is_empty() => base,
                _ => name,
            };
            (name != "(after all)").then(|| (file, name.to_string()))
        })
        .collect()
}

/// A word as the tokenizer reads it back.
pub fn quote(w: &str) -> String {
    if !w.is_empty() && !w.chars().any(|c| c.is_whitespace() || "'\"\\".contains(c)) {
        return w.to_string();
    }
    let breaks = w.contains(['\n', '\r']);
    if w.contains('"') && !w.contains('\'') && !breaks {
        return format!("'{w}'");
    }
    format!("\"{}\"", w.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r"))
}

/// The step `line` with its locator flags replaced by `locator`'s.
pub fn rewrite(line: &str, locator: &str) -> Result<String, String> {
    let indent = &line[..line.len() - line.trim_start().len()];
    let words = tokenize(line.trim())?;
    let new = tokenize(locator)?;
    let mut out = Vec::new();
    let mut at = None;
    let mut i = 0;
    while i < words.len() {
        if LOCATOR.contains(&words[i].as_str()) && i + 1 < words.len() {
            at.get_or_insert(out.len());
            i += 2;
            continue;
        }
        out.push(words[i].clone());
        i += 1;
    }
    let at = at.ok_or("the step has no locator to replace (--role/--name, --text, --label, --selector, …)")?;
    out.splice(at..at, new);
    Ok(format!("{indent}{}", out.iter().map(|w| quote(w)).collect::<Vec<_>>().join(" ")))
}

/// Why `--all` leaves a step as it is, however close its first suggestion:
/// nobody looks at it before it is in the test, and an element that is gone
/// can be the very defect the test is for. The same role under another name is
/// a repair, unless a number in it changed, only its middle did, or a second
/// element fits as well: "Add Widget to cart" is no new name for "Add Hinge to
/// cart". A step that
/// names no role says nothing but its words, and "Cart" is in "Add to cart":
/// there the words have to be the same, and those of an id too. The rest is a
/// different test, which could pass over that defect.
fn held(step: &str, nearest: &[(String, String, f64)], min: f64) -> Option<String> {
    let (element, locator, _) = nearest.first()?;
    // A step put before this one doesn't change what it looks for.
    if locator.starts_with(BEFORE) {
        return None;
    }
    // A line that doesn't read as words has an error of its own (`rewrite`).
    let (words, new) = (tokenize(step).ok()?, tokenize(locator).ok()?);
    let was = |flag: &str| value_of(&words, flag);
    let now = |flag: &str| value_of(&new, flag);
    if words.first().is_some_and(|w| w == "expect") {
        return Some("--all doesn't change what an expect looks at".into());
    }
    if let Some(flag) = ["--near", "--nth"].into_iter().find(|f| was(f).is_some()) {
        return Some(format!("--all doesn't drop a {flag}: {element} may be another one"));
    }
    if LOCATOR.iter().any(|f| was(f).is_some_and(|v| v.contains("${"))) {
        return Some(format!("--all doesn't put one value, here {element}, in place of a ${{…}}"));
    }
    if let Some(flag) = ["--testid", "--selector"].into_iter().find(|f| was(f).is_some()) {
        return match (was(flag)?, now(flag)) {
            (_, None) => Some(format!("--all doesn't replace a {flag} with a name on the page, here {element}")),
            (id, Some(other)) if same_words(id, other) => None,
            (id, Some(other)) => {
                Some(format!("--all takes another id only if its words are the same, here {id} to {other}"))
            }
        };
    }
    let name = ["--name", "--text", "--label", "--placeholder"].into_iter().find_map(was);
    let other = now("--name").or(now("--text")).unwrap_or("");
    let same = name.is_some_and(|n| same_words(n, other));
    let Some(role) = was("--role") else {
        return (!same).then(|| {
            let name = name.unwrap_or("");
            format!("without a --role, --all takes a name only if its words are the same, here \"{name}\" to {element}")
        });
    };
    let alike = |locator: &str| {
        let words = tokenize(locator).unwrap_or_default();
        value_of(&words, "--role").is_some_and(|r| r.eq_ignore_ascii_case(role))
    };
    if !alike(locator) {
        return Some(format!("--all doesn't change the role a step asks for, here {role} to {element}"));
    }
    if same {
        return None;
    }
    if name.is_some_and(|n| numbers(n) != numbers(other)) {
        return Some(format!("--all doesn't change a number in a name, here to {element}"));
    }
    if name.is_some_and(|n| another_row(n, other)) {
        return Some(format!("{element} may be the same button of another row, and --all doesn't change rows"));
    }
    let second = nearest[1..].iter().find(|(_, l, p)| *p >= min && alike(l));
    second.map(|(e, ..)| format!("{element} and {e} both come close, and --all doesn't choose"))
}

/// Whether two names start and end with the same words and have others in
/// between: "Add Hinge to cart" and "Add Widget to cart".
fn another_row(a: &str, b: &str) -> bool {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count();
    start > 0 && end > 0 && start + end < a.len().min(b.len())
}

/// The value of a locator flag among a step's words, paired as `rewrite`
/// pairs them.
fn value_of<'a>(words: &'a [String], flag: &str) -> Option<&'a str> {
    let mut i = 0;
    while i + 1 < words.len() {
        if words[i] == flag {
            return Some(&words[i + 1]);
        }
        i += if LOCATOR.contains(&words[i].as_str()) { 2 } else { 1 };
    }
    None
}

struct Failure {
    file: PathBuf,
    line: usize,
    text: String,
    nearest: Vec<(String, String, f64)>,
}

/// The last run's failures as it kept them (`bitti_failure`).
pub fn last_run() -> Result<Value, String> {
    let text = std::fs::read_to_string(LAST_RUN).map_err(|_| format!("no {LAST_RUN}: run the tests first"))?;
    serde_json::from_str(&text).map_err(|e| format!("{LAST_RUN}: {e}"))
}

/// The failures that have suggestions.
fn load() -> Result<(Vec<Failure>, usize), String> {
    let v = last_run()?;
    let failed = v["failures"].as_array().map_or(0, Vec::len);
    let with = v["failures"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| Failure {
            file: PathBuf::from(f["file"].as_str().unwrap_or("")),
            line: f["line"].as_u64().unwrap_or(0) as usize,
            text: f["text"].as_str().unwrap_or("").to_string(),
            nearest: f["nearest"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|n| {
                    (
                        n["element"].as_str().unwrap_or("").to_string(),
                        n["locator"].as_str().unwrap_or("").to_string(),
                        n["p"].as_f64().unwrap_or(0.0),
                    )
                })
                .collect(),
        })
        .filter(|f| !f.nearest.is_empty())
        .collect();
    Ok((with, failed))
}

/// Why the last run left nothing to fix: no failures, or failures with no
/// element near enough on the page to suggest.
fn nothing(failed: usize) -> String {
    match failed {
        0 => "nothing to fix: the last run had no failures\n".into(),
        1 => "nothing to fix: the last run's one failure had no similar element on the page to suggest \
              (its screenshot is under .bitti/runs)\n"
            .into(),
        n => format!(
            "nothing to fix: none of the last run's {n} failures had a similar element on the page to \
             suggest (their screenshots are under .bitti/runs)\n"
        ),
    }
}

/// `bitti fix --help`.
pub const HELP: &str = "\
usage: bitti fix [<file>:<line>] [--use <n>] [--all [--min <p>]]

Puts a suggestion from the last run into the step that failed. A run keeps,
for each step whose element wasn't found, the elements on the page most like
it (.bitti/last-run.json).

  bitti fix                 list each failing step and its suggestions
  bitti fix shop.bt:12      put suggestion 1 into that step
  --use <n>                     put suggestion n instead
  --all                         fix every failing step with its first
                                suggestion, if it scores --min or more.
                                Leaves alone what could become another test,
                                and says why: --use n takes any suggestion
  --min <p>                     the least score --all takes (0 to 1; 0.6)
";

fn shown(p: &Path) -> String {
    std::env::current_dir()
        .ok()
        .and_then(|cwd| p.strip_prefix(cwd).ok().map(|r| r.display().to_string()))
        .unwrap_or_else(|| p.display().to_string())
}

/// What to say before the command that takes a suggestion, and which one it
/// takes: the first, if it is close.
pub fn pick(nearest: &[(String, String, f64)]) -> (&'static str, &'static str) {
    match nearest.first() {
        Some((_, _, p)) if *p >= CLOSE => ("", "1"),
        _ => ("none is close; look at the page, then ", "<n>"),
    }
}

/// Apply suggestion `n` (1-based) to one failure's line in its file.
fn apply(f: &Failure, n: usize) -> Result<String, String> {
    if f.file.extension().is_some_and(|e| e == "feature") {
        return Err(format!(
            "{}:{} is a .feature step: change the `step` block it runs, or its phrase",
            shown(&f.file),
            f.line
        ));
    }
    let (_, locator, _) = f
        .nearest
        .get(n.wrapping_sub(1))
        .ok_or_else(|| format!("{}:{} has {} suggestion(s), not {n}", shown(&f.file), f.line, f.nearest.len()))?;
    let text = std::fs::read_to_string(&f.file).map_err(|e| format!("{}: {e}", f.file.display()))?;
    let mut lines: Vec<&str> = text.split('\n').collect();
    let old = lines.get(f.line.wrapping_sub(1)).copied().unwrap_or("");
    if old.trim_end_matches('\r').trim() != f.text {
        return Err(format!(
            "{}:{} isn't `{}` anymore (edited since, or the step is in a file it uses): nothing changed",
            shown(&f.file),
            f.line,
            f.text
        ));
    }
    let cr = if old.ends_with('\r') { "\r" } else { "" };
    if let Some(step) = locator.strip_prefix(BEFORE) {
        let indent = &old[..old.len() - old.trim_start().len()];
        let new = format!("{indent}{step}{cr}");
        let said = format!("{}:{}\n  + {}\n    {}\n", shown(&f.file), f.line, new.trim(), old.trim());
        lines.insert(f.line - 1, &new);
        std::fs::write(&f.file, lines.join("\n")).map_err(|e| format!("{}: {e}", f.file.display()))?;
        return Ok(said);
    }
    let new = rewrite(old.trim_end_matches('\r'), locator)? + cr;
    let said = format!("{}:{}\n  - {}\n  + {}\n", shown(&f.file), f.line, old.trim(), new.trim());
    lines[f.line - 1] = &new;
    std::fs::write(&f.file, lines.join("\n")).map_err(|e| format!("{}: {e}", f.file.display()))?;
    Ok(said)
}

/// `bitti fix [<file>:<line>] [--use <n>] [--all [--min <p>]]`.
pub fn main(args: &[String]) -> Result<String, String> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return Ok(HELP.to_string());
    }
    let (failures, failed) = load()?;
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let n: usize = match flag("--use") {
        Some(v) => v.parse().map_err(|_| format!("--use takes a number, not {v:?}"))?,
        None => 1,
    };
    let min: f64 = match flag("--min") {
        Some(v) => v.parse().map_err(|_| format!("--min takes a number from 0 to 1, not {v:?}"))?,
        None => 0.6,
    };
    let at = args
        .iter()
        .find(|a| !a.starts_with("--") && a.contains(':') && Some(*a) != flag("--use") && Some(*a) != flag("--min"));
    if let Some(at) = at {
        let (file, line) = at.rsplit_once(':').ok_or("expected <file>:<line>")?;
        let line: usize = line.parse().map_err(|_| format!("expected <file>:<line>, not {at:?}"))?;
        let want = std::path::absolute(file).unwrap_or_else(|_| PathBuf::from(file));
        let f = failures
            .iter()
            .find(|f| f.line == line && f.file == want)
            .ok_or_else(|| format!("the last run has no suggestion for {at}"))?;
        if flag("--use").is_none() && pick(&f.nearest).1 != "1" {
            return Err(format!("no suggestion for {at} is close: look at the page, then name one with --use <n>"));
        }
        return apply(f, n);
    }
    if args.iter().any(|a| a == "--all") {
        let mut out = String::new();
        for f in &failures {
            let at = format!("{}:{}", shown(&f.file), f.line);
            match f.nearest.first() {
                Some((_, _, p)) if *p < min => {
                    out.push_str(&format!("{at} kept: no suggestion scored {min} or more\n"));
                }
                Some(_) => match held(&f.text, &f.nearest, min) {
                    Some(why) => out.push_str(&format!("{at} kept: {why} (bitti fix {at} --use 1 does)\n")),
                    None => out.push_str(&apply(f, 1).unwrap_or_else(|e| format!("{e}\n"))),
                },
                None => {}
            }
        }
        return Ok(if out.is_empty() { nothing(failed) } else { out });
    }
    let mut out = String::new();
    for f in &failures {
        out.push_str(&format!("{}:{}  {}\n", shown(&f.file), f.line, f.text));
        for (i, (e, l, p)) in f.nearest.iter().enumerate() {
            out.push_str(&format!("  {}. {e}   {l}   {p:.2}\n", i + 1));
        }
        let (look, n) = pick(&f.nearest);
        out.push_str(&format!("  {look}bitti fix {}:{} --use {n}\n", shown(&f.file), f.line));
    }
    Ok(if out.is_empty() { nothing(failed) } else { out })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_locator_changes() {
        assert_eq!(
            rewrite(
                "  click --role button --name \"Accept everything\" --timeout-ms 500",
                "--role button --name \"Accept all\""
            )
            .unwrap(),
            "  click --role button --name \"Accept all\" --timeout-ms 500"
        );
        assert_eq!(
            rewrite("    expect --text Total visible", "--role heading --name 'Order total'").unwrap(),
            "    expect --role heading --name \"Order total\" visible"
        );
        assert_eq!(
            rewrite("  fill --label Email --frame '#pay' ${email}", "--label E-mail").unwrap(),
            "  fill --label E-mail --frame #pay ${email}"
        );
        assert!(rewrite("  goto /cart", "--text x").is_err());
        // What it writes reads back as the same words.
        for w in
            ["a b", "say \"hi\"", "it's \"x\"", "back\\slash", "", "plain", "two\nlines", "say \"hi\"\r\nthen", "a\\nb"]
        {
            assert_eq!(tokenize(&quote(w)).unwrap(), [w], "{w:?} as {}", quote(w));
        }
    }

    #[test]
    fn all_holds_back_what_would_be_another_test() {
        let named = |role: &str, name: &str, p: f64| {
            (format!("{role} \"{name}\""), format!("--role {role} --name \"{name}\""), p)
        };
        let id = |locator: &str| vec![("span \"2\"".to_string(), locator.to_string(), 1.0)];
        let (link, button) = (vec![named("link", "Cart", 0.71)], vec![named("button", "Add to basket", 0.7)]);
        let text = vec![("StaticText \"Add to cart\"".to_string(), "--text \"Add to cart\"".to_string(), 0.9)];
        let row = vec![named("button", "Add Widget to cart", 0.9), named("button", "Add Bolt to cart", 0.8)];
        let two = vec![named("button", "Buy Widget", 0.8), named("button", "Buy Bolt", 0.7)];
        for (step, to, why) in [
            // Another role, or none.
            ("click --role button --name \"Add to cart\"", &link, "button to link \"Cart\""),
            ("click --name \"Add to cart\" --role button", &text, "button to StaticText"),
            // Any expect, the same role too.
            ("expect --role button --name \"Add to cart\" text is Add", &button, "an expect"),
            ("expect not --testid cart-count text is 2", &link, "an expect"),
            // No role: other words, fewer or more.
            ("click --text \"Add to cart\"", &link, "\"Add to cart\" to link \"Cart\""),
            ("click --name \"Add to cart\"", &link, "without a --role"),
            ("click --label \"Add to cart\"", &button, "without a --role"),
            ("fill --placeholder Name Ada", &vec![named("textbox", "Last name", 0.8)], "without a --role"),
            // An id, in any step that reads or acts.
            ("click --testid cart", &link, "a --testid with a name"),
            ("save n = get text --selector \"#cart\"", &link, "a --selector with a name"),
            ("click --testid cart-count", &id("--testid cart"), "here cart-count to cart"),
            ("click --selector \"#step1\"", &id("--selector \"#step2\""), "here #step1 to #step2"),
            // The one next to it in a list.
            ("click --role button --name \"Add Hinge to cart\"", &row, "another row"),
            ("click --role button --name \"Buy Hinge\"", &two, "both come close"),
            ("click --role link --name \"Page 2\"", &vec![named("link", "Page 3", 0.9)], "a number"),
            ("click --role button --name \"Add to cart\" --near Hinge", &button, "a --near"),
            ("click --selector .add --nth 2", &id("--selector .add"), "a --nth"),
            ("click --role button --name \"Add ${item}\"", &button, "${…}"),
        ] {
            let said = held(step, to, 0.6).unwrap_or_else(|| panic!("{step} isn't held"));
            assert!(said.contains(why), "{step}: {said}");
        }
        for (step, to) in [
            // A new name on the same role, the only one that fits.
            ("click --role button --name \"Add to cart\"", &button),
            ("click --role Button --name \"Add to cart\" --timeout-ms 500", &button),
            ("click --role button --name \"Add widget to cart!\"", &row),
            // The same words.
            ("click --text \"Add to cart\"", &text),
            ("click --label \"Check out\"", &vec![named("button", "Checkout", 0.9)]),
            ("click --testid cartCount", &id("--testid cart-count")),
            ("save n = get text --selector \"#cart_count b\"", &id("--selector \"#cart-count b\"")),
            // A flag's name as a value is no flag.
            ("click --text --testid", &vec![named("button", "Testid", 0.9)]),
            // A step to put before it changes nothing in it.
            (
                "click --testid buy",
                &vec![("button \"Accept\"".into(), "before: optional click --role button --name Accept".into(), 0.9)],
            ),
        ] {
            assert_eq!(held(step, to, 0.6), None, "{step}");
        }
        // One that scores too low to be taken is no second choice.
        assert_eq!(held("click --role button --name \"Buy Hinge\"", &two, 0.75), None);
        assert!(another_row("Remove Mug from cart", "Remove Desk lamp from cart"));
        for (a, b) in [("Save changes", "Save all changes"), ("Add to cart", "Add to basket"), ("Pay", "Pay now")] {
            assert!(!another_row(a, b) && !another_row(b, a), "{a}, {b}");
        }
    }
}
