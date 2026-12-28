//! When a step's element isn't there: what on the page comes closest, as
//! locators the step could use instead. Ranked from navigera's `ax` tree by
//! how alike the names are (letter pairs in common), whether the role is the
//! one asked for or one the step can act on, and whether the page has it
//! once. A step that goes by an id or a test id gets the ids that the page has
//! instead (`by_id`). No model involved.

use serde_json::Value;

/// What a step looked for, from its target flags.
#[derive(Debug, Default, PartialEq)]
pub struct Wanted {
    pub role: Option<String>,
    pub name: Option<String>,
    /// The step acts on its element (`click`, `fill`), or only reads it.
    pub acts: bool,
    /// The roles such a step can act on; empty: any.
    pub fits: &'static [&'static str],
    /// The name is the words of an id: a name with another number is another row.
    pub from_id: bool,
    /// The step clicks: a field is a poor guess for the words on a button.
    pub clicks: bool,
}

/// What `fill` can act on.
const FIELDS: &[&str] = &["textbox", "searchbox", "combobox", "spinbutton"];

/// What a step can act on, by its first word: a label's text is no repair
/// for a `fill`.
fn fits(op: &str) -> &'static [&'static str] {
    match op {
        "fill" | "type" => FIELDS,
        "select" => &["combobox", "listbox"],
        "check" | "uncheck" => &["checkbox", "radio", "switch"],
        _ => &[],
    }
}

/// What a step does with its element, whatever it goes by.
pub fn acting(words: &[String]) -> Wanted {
    let op = words.first().map(String::as_str).unwrap_or("");
    // An `expect` comes as its target's flags, with no word before them.
    let acts = !op.starts_with("--") && !matches!(op, "get" | "is" | "wait" | "ax" | "screenshot");
    Wanted { acts, fits: fits(op), clicks: matches!(op, "click" | "dblclick"), ..Wanted::default() }
}

/// The `--role/--name/--text/--label/--placeholder` a step gave, or the words
/// of its id.
pub fn wanted(words: &[String]) -> Option<Wanted> {
    let mut w = acting(words);
    let mut i = 0;
    while i + 1 < words.len() {
        let v = words[i + 1].clone();
        match words[i].as_str() {
            "--role" => w.role = Some(v.to_lowercase()),
            "--name" | "--text" | "--label" | "--placeholder" if w.name.is_none() => w.name = Some(v),
            flag if w.name.is_none() => {
                w.name = id_words(flag, &v);
                w.from_id = w.name.is_some();
            }
            _ => {}
        }
        i += 1;
    }
    (w.role.is_some() || w.name.is_some()).then_some(w)
}

/// The id or test id that names a step's element, as words a name can be
/// compared with: `#add-to-cart` was hardly on anything but "Add to cart".
/// Only of the element itself: the id in `#cart .remove` is its list's.
fn id_words(flag: &str, value: &str) -> Option<String> {
    let id = match flag {
        "--testid" => value,
        "--selector" => {
            let last = value.rsplit([' ', '>', '+', '~']).next()?;
            let id = last.split_once('#')?.1;
            id.split(['.', ':', '[']).next()?
        }
        _ => return None,
    };
    Some(spaced(id)).filter(|w| !w.is_empty())
}

/// An id as words: `cartCount`, `cart-count` and `cart_count` are `cart count`.
fn spaced(id: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    for c in id.chars() {
        let apart = c.is_uppercase() && last.is_lowercase() || c.is_numeric() != last.is_numeric();
        if !c.is_alphanumeric() || apart {
            out.push(' ');
        }
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        }
        last = c;
    }
    norm(&out)
}

/// The numbers in a name or an id, in their order.
pub fn numbers(name: &str) -> Vec<&str> {
    name.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty()).collect()
}

/// Whether two names or ids are the same words: only capitals, spaces and
/// punctuation differ.
pub fn same_words(a: &str, b: &str) -> bool {
    let bare = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let (a, b) = (bare(a), bare(b));
    a == b && !a.is_empty()
}

const NAMED_ROLES: &[&str] = &[
    "button",
    "link",
    "textbox",
    "searchbox",
    "checkbox",
    "radio",
    "combobox",
    "listbox",
    "option",
    "tab",
    "menuitem",
    "switch",
    "slider",
    "spinbutton",
    "heading",
];

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Dice's coefficient on letter pairs: 1 for the same text, 0 for nothing
/// in common.
fn alike(a: &str, b: &str) -> f64 {
    let (a, b) = (norm(a), norm(b));
    if a == b {
        return 1.0;
    }
    let pairs = |s: &str| -> Vec<(char, char)> {
        let c: Vec<char> = s.chars().collect();
        c.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let (pa, mut pb) = (pairs(&a), pairs(&b));
    if pa.is_empty() || pb.is_empty() {
        return 0.0;
    }
    let total = pa.len() + pb.len();
    let mut common = 0;
    for p in &pa {
        if let Some(k) = pb.iter().position(|q| q == p) {
            pb.swap_remove(k);
            common += 1;
        }
    }
    let score = 2.0 * common as f64 / total as f64;
    // One contained in the other is closer than shared letters suggest.
    if a.contains(&b) || b.contains(&a) {
        (score + 0.25).min(0.99)
    } else {
        score
    }
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$"))
}

/// The named elements of `ax`'s text tree (`- button "Pay" [ref=12]`),
/// frames included, which the flat JSON list leaves out; as `rank` reads them.
/// The tree also tells what else the page made clickable: a heading with a
/// number (`- heading "More" [level=2, ref=11]`), and other text as `- clickable
/// [ref=13]: Menu`.
pub fn from_tree(text: &str) -> Vec<Value> {
    let named = regex::Regex::new(r#"^\s*- ([a-z]+) "((?:[^"\\]|\\.)*)"(?: \[([^\]]*)\])?"#).expect("a valid pattern");
    let clickable = regex::Regex::new(r"^\s*- clickable(?: \[[^\]]*\])?: (.+)$").expect("a valid pattern");
    text.lines()
        .filter_map(|l| {
            if let Some(c) = named.captures(l) {
                let name = c[2].replace("\\\"", "\"").replace("\\\\", "\\");
                let mut node = serde_json::json!({"role": &c[1], "name": name, "tree": true});
                if &c[1] == "heading" && c.get(3).is_some_and(|state| state.as_str().contains("ref=")) {
                    node["clickable"] = true.into();
                }
                return Some(node);
            }
            let c = clickable.captures(l)?;
            Some(serde_json::json!({"role": "clickable", "name": &c[1], "tree": true, "clickable": true}))
        })
        .collect()
}

/// Up to `n` candidates: (`role "name"`, a locator for it, score).
pub fn rank(ax: &Value, want: &Wanted, n: usize) -> Vec<(String, String, f64)> {
    let mut out: Vec<(String, String, f64)> = Vec::new();
    // Each locator once, in one hash lookup: a long page has thousands of
    // close names, and scanning what is already kept for each node would be quadratic.
    let mut seen = std::collections::HashSet::new();
    // How often the page has each name: the flat list and the tree
    // (`from_tree`) both have most elements, so each is counted by itself.
    let mut times: std::collections::HashMap<(bool, &str, &str), usize> = std::collections::HashMap::new();
    // The headings and texts that the page made clickable.
    let mut clickable = std::collections::HashSet::new();
    for node in ax.as_array().into_iter().flatten() {
        let word = |k: &str| node.get(k).and_then(Value::as_str).unwrap_or("").trim();
        *times.entry((node.get("tree").is_some(), word("role"), word("name"))).or_default() += 1;
        if node.get("clickable").is_some() {
            clickable.insert(word("name"));
        }
    }
    for node in ax.as_array().into_iter().flatten() {
        let role = node.get("role").and_then(Value::as_str).unwrap_or("");
        let name = node.get("name").and_then(Value::as_str).unwrap_or("").trim();
        if name.is_empty() || name.len() > 80 || role == "RootWebArea" {
            continue;
        }
        let named = NAMED_ROLES.contains(&role);
        if !named && role != "StaticText" || !want.fits.is_empty() && !want.fits.contains(&role) {
            continue;
        }
        let mut score = match &want.name {
            Some(w) if want.from_id && !numbers(name).is_empty() && numbers(w) != numbers(name) => 0.0,
            Some(w) => alike(w, name),
            None => 0.5,
        };
        match &want.role {
            Some(r) if r == role => score += 0.15,
            Some(_) => score -= 0.1,
            // A click is hardly ever meant for a heading or a text that does
            // nothing, however close its words are.
            None if want.clicks && (!named || role == "heading") && !clickable.contains(name) => score -= 0.25,
            // A step that acts: a control before the text that names it.
            None if want.acts && !named || want.clicks && FIELDS.contains(&role) => score -= 0.1,
            None => {}
        }
        // A name the page has several times would find the first of them.
        if want.acts && [true, false].iter().any(|tree| times.get(&(*tree, role, name)).is_some_and(|n| *n > 1)) {
            score -= 0.15;
        }
        if score < CLOSE {
            continue;
        }
        let locator =
            if named { format!("--role {role} --name {}", quote(name)) } else { format!("--text {}", quote(name)) };
        if !seen.insert(locator.clone()) {
            continue;
        }
        out.push((format!("{role} {}", quote(name)), locator, score.min(1.0)));
    }
    out.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(n);
    out
}

/// What a step looks for by an id, for `IDS_JS`: its `--selector` or
/// `--testid`, and the `--frame` it is in.
pub fn ids(words: &[String]) -> Option<Value> {
    let of = |flag: &str| words.iter().position(|w| w == flag).and_then(|i| words.get(i + 1));
    let (selector, testid) = (of("--selector"), of("--testid"));
    (selector.is_some_and(|s| s.contains(['#', '['])) || testid.is_some())
        .then(|| serde_json::json!({"selector": selector, "testid": testid, "frame": of("--frame")}))
}

/// The ids of one kind that the page has in place of one that it doesn't
/// have: `{was, now, selector | testid, role, name, times, shown, reacts}` for
/// each. In `--selector "#cart .remove"` only `#cart` is replaced, and only by
/// an id that has a `.remove` in it. An id that is on the page gives none: the
/// step failed for another reason.
pub const IDS_JS: &str = r#"(q) => {
  const TEST = ['data-testid', 'data-test-id', 'data-test', 'data-qa'];
  const docs = [];
  const walk = (d) => { docs.push(d); for (const f of d.querySelectorAll('iframe,frame')) { let c = null; try { c = f.contentDocument; } catch (_) {} if (c) walk(c); } };
  if (q.frame) {
    let at = [document];
    for (const part of q.frame.split('>>')) at = at.map((d) => { try { return d.querySelector(part.trim()).contentDocument; } catch (_) { return null; } }).filter(Boolean);
    docs.push(...at);
  } else walk(document);
  const roots = [];
  const open = (r) => { roots.push(r); for (const e of r.querySelectorAll('*')) if (e.shadowRoot) open(e.shadowRoot); };
  docs.forEach(open);
  const find = (sel) => {
    let at = docs, els = [];
    for (const part of sel.split('>>>')) { els = at.flatMap((r) => [...r.querySelectorAll(part)]); at = els.map((e) => e.shadowRoot).filter(Boolean); }
    return els;
  };
  const values = (attrs) => new Set(roots.flatMap((r) => [...r.querySelectorAll(attrs.map((a) => `[${a}]`).join())].map((e) => attrs.map((a) => e.getAttribute(a)).find(Boolean))).filter(Boolean));
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim();
  const role = (e) => {
    const t = e.localName, k = e.type;
    if (e.getAttribute('role')) return e.getAttribute('role').trim().split(' ')[0];
    if (t === 'a' && e.hasAttribute('href')) return 'link';
    if (t === 'button' || t === 'summary' || t === 'input' && /^(button|submit|reset|image)$/.test(k)) return 'button';
    if (t === 'select') return e.multiple || e.size > 1 ? 'listbox' : 'combobox';
    if (t === 'input') return { checkbox: k, radio: k, range: 'slider', number: 'spinbutton', search: 'searchbox', file: 'file', hidden: 'hidden' }[k] || 'textbox';
    return t === 'textarea' || e.isContentEditable ? 'textbox' : /^h[1-6]$/.test(t) ? 'heading' : t;
  };
  const name = (e) => {
    const label = e.labels && e.labels[0] && e.labels[0].innerText;
    const field = /^(input|select|textarea)$/.test(e.localName);
    const text = field ? (/^(button|submit|reset)$/.test(e.type) ? e.value : e.placeholder) : e.textContent.length > 300 ? '' : e.innerText;
    const s = norm(e.getAttribute('aria-label') || label || text || e.title || e.alt);
    return s.length > 60 ? s.slice(0, 59) + '…' : s;
  };
  const shown = (e) => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && e.ownerDocument.defaultView.getComputedStyle(e).visibility !== 'hidden'; };
  const reacts = (e) => !!e.onclick || e.ownerDocument.defaultView.getComputedStyle(e).cursor === 'pointer';
  const out = [];
  const add = (was, now, how, els) => out.push({ was, now, ...how, role: role(els[0]), name: name(els[0]), times: els.length, shown: els.some(shown), reacts: els.some(reacts) });
  if (q.testid) {
    const on = values(TEST);
    if (on.has(q.testid)) return [];
    for (const v of on) add(q.testid, v, { testid: v }, roots.flatMap((r) => [...r.querySelectorAll(TEST.map((a) => `[${a}=${JSON.stringify(v)}]`).join())]));
    return out;
  }
  const sel = q.selector;
  const ID = /#((?:\\.|[\w-]|[^\x00-\x7f])+)|\[\s*(id|name|data-testid|data-test-id|data-test|data-qa)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\]\s"']+))\s*\]|\[[^\]]*\]/g;
  for (const m of sel.matchAll(ID)) {
    const attr = m[1] ? 'id' : m[2];
    if (!attr || /:not\([^)]*$/.test(sel.slice(0, m.index))) continue;
    const was = m[1] ? m[1].replace(/\\(?:([0-9a-f]{1,6}) ?|(.))/gi, (_, h, c) => h ? String.fromCodePoint(parseInt(h, 16)) : c) : m[3] ?? m[4] ?? m[5];
    const on = values([attr]);
    if (on.has(was)) continue;
    for (const v of on) {
      const s = sel.slice(0, m.index) + (m[1] ? '#' + CSS.escape(v) : `[${attr}=${JSON.stringify(v)}]`) + sel.slice(m.index + m[0].length);
      let els = [];
      try { els = find(s); } catch (_) {}
      if (els.length) add(was, v, { selector: s }, els);
    }
  }
  return out;
}"#;

/// A suggestion that scores less has nothing in common with what the step
/// looked for but its place: someone has to look at the page first.
pub const CLOSE: f64 = 0.35;

/// What a page never shows, as `IDS_JS` names it.
const UNSEEN: &[&str] = &["script", "style", "template", "noscript", "meta", "hidden"];

/// The ids that `IDS_JS` found, by how alike they are to the one that is
/// gone, as `rank` gives its candidates: those that are close, and the others.
/// A new id can be another word altogether (`#go`, now `#submit`), so of the
/// others come first what the step can act on and no test names yet (`named`).
pub fn by_id(found: &Value, want: &Wanted, named: impl Fn(&str) -> bool) -> [Vec<(String, String, f64)>; 2] {
    let mut out: Vec<(bool, bool, (String, String, f64))> = Vec::new();
    for f in found.as_array().into_iter().flatten() {
        let word = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("");
        let role = word("role");
        if !want.fits.is_empty() && !want.fits.contains(&role) {
            continue;
        }
        // What a click is hardly ever meant for: a field, or a box that does nothing.
        let idle = want.clicks
            && (FIELDS.contains(&role) || f["reacts"] != true && (!NAMED_ROLES.contains(&role) || role == "heading"));
        let mut score = alike(&spaced(word("was")), &spaced(word("now")));
        // A step that acts wants the one element with this id, and one that shows.
        let hidden = f["shown"] == false;
        if want.acts && hidden {
            score -= 0.2;
        }
        if want.acts && f["times"].as_u64().is_some_and(|n| n > 1) {
            score -= 0.15;
        }
        // The box around a button has half its id: `#detail` for `#detail-add`.
        // With another number it is the same thing of another row.
        if idle || numbers(word("was")) != numbers(word("now")) {
            score = score.min(CLOSE - 0.01);
        }
        // A page has many ids for a step that reads: only those that no test names.
        // One that is hidden may be a message that has gone again by now.
        let far = score < CLOSE;
        let taken = far && named(word("now"));
        if far && hidden && (want.acts || UNSEEN.contains(&role)) || taken && !want.acts {
            continue;
        }
        let locator = match f["testid"].as_str() {
            Some(id) => format!("--testid {}", crate::fix::quote(id)),
            None => format!("--selector {}", crate::fix::quote(word("selector"))),
        };
        let name = word("name");
        let element = if name.is_empty() { role.to_string() } else { format!("{role} {}", quote(name)) };
        out.push((idle || far && hidden, taken, (element, locator, score.clamp(0.0, 1.0))));
    }
    out.sort_by(|(i, a, x), (j, b, y)| {
        (i, a).cmp(&(j, b)).then(y.2.partial_cmp(&x.2).unwrap_or(std::cmp::Ordering::Equal))
    });
    let (close, far) = out.into_iter().map(|(.., c)| c).partition(|c| c.2 >= CLOSE);
    [close, far]
}

/// Whether the text of the tests names an id: `#id`, `[id="id"]` or `--testid id`.
pub fn names_id(tests: &str, id: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    !id.is_empty()
        && tests.match_indices(id).any(|(at, _)| {
            let (before, after) = (&tests[..at], &tests[at + id.len()..]);
            let before = before.strip_suffix(['"', '\'']).unwrap_or(before);
            !after.starts_with(word) && (before.ends_with(['#', '=']) || before.ends_with("--testid "))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_names_rank_first() {
        let ax = serde_json::json!([
            {"role": "RootWebArea", "name": "Cart"},
            {"role": "button", "name": "Apply code"},
            {"role": "link", "name": "Coupons help"},
            {"role": "button", "name": "Proceed to checkout"},
            {"role": "StaticText", "name": "Your cart is empty."},
        ]);
        let want = wanted(&["--role".into(), "button".into(), "--name".into(), "Apply coupon".into()]).unwrap();
        let r = rank(&ax, &want, 3);
        assert_eq!(r[0].1, "--role button --name \"Apply code\"");
        assert!(r.iter().all(|c| !c.0.contains("RootWebArea")));
        let want = wanted(&["--text".into(), "Continue-shoping".into()]).unwrap();
        let ax =
            serde_json::json!([{"role": "link", "name": "Continue shopping"}, {"role": "StaticText", "name": "0"}]);
        assert_eq!(rank(&ax, &want, 3)[0].1, "--role link --name \"Continue shopping\"");
        assert_eq!(wanted(&["--selector".into(), ".x".into()]), None);
        // A step that fills in takes a field, not the label's text beside it.
        let form = serde_json::json!([
            {"role": "StaticText", "name": "Name"}, {"role": "textbox", "name": "Name"},
            {"role": "StaticText", "name": "Gift wrap"}, {"role": "checkbox", "name": "Wrap it as a gift"},
        ]);
        let first = |ax: &Value, words: &[&str]| {
            let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            rank(ax, &wanted(&words).unwrap(), 3).into_iter().map(|c| c.1).collect::<Vec<_>>()
        };
        assert_eq!(first(&form, &["fill", "--label", "Full name", "Ada"]), ["--role textbox --name \"Name\""]);
        assert_eq!(first(&form, &["check", "--label", "Gift wrap"]), ["--role checkbox --name \"Wrap it as a gift\""]);
        // A click takes the control, not the text in it.
        let pay = serde_json::json!([
            {"role": "StaticText", "name": "Place order"}, {"role": "button", "name": "Place order"},
        ]);
        assert_eq!(first(&pay, &["click", "--text", "Place my order"])[0], "--role button --name \"Place order\"");
        // ... and the button rather than the field beside it, unless the step says a field.
        let coupon = serde_json::json!([
            {"role": "textbox", "name": "Coupon code"}, {"role": "button", "name": "Apply coupon"},
        ]);
        assert_eq!(first(&coupon, &["click", "--text", "Use coupon"])[0], "--role button --name \"Apply coupon\"");
        let field = ["click", "--role", "textbox", "--name", "Use coupon"];
        assert_eq!(first(&coupon, &field)[0], "--role textbox --name \"Coupon code\"");
        // ... and the button rather than a heading whose words are closer,
        // unless the page made the heading clickable.
        let order = serde_json::json!([
            {"role": "heading", "name": "Your order"}, {"role": "button", "name": "Place order"},
            {"role": "heading", "name": "More details"}, {"role": "button", "name": "Show dates"},
            {"role": "StaticText", "name": "Open the menu"}, {"role": "button", "name": "Open many"},
        ]);
        assert_eq!(first(&order, &["click", "--text", "Order now"])[0], "--role button --name \"Place order\"");
        assert_eq!(first(&order, &["click", "--text", "Show details"])[0], "--role button --name \"Show dates\"");
        assert_eq!(first(&order, &["click", "--text", "Open menus"])[0], "--role button --name \"Open many\"");
        assert_eq!(first(&order, &["--text", "Order now"])[0], "--role heading --name \"Your order\"");
        let tree = "- heading \"Your order\" [level=1]\n- heading \"More details\" [level=2, ref=11]\n\
                    - clickable [ref=13]: Open the menu\n";
        let mut both = order.as_array().unwrap().clone();
        both.extend(from_tree(tree));
        let both = Value::Array(both);
        assert_eq!(first(&both, &["click", "--text", "Order now"])[0], "--role button --name \"Place order\"");
        assert_eq!(first(&both, &["click", "--text", "Show details"])[0], "--role heading --name \"More details\"");
        assert_eq!(first(&both, &["click", "--text", "Open menus"])[0], "--text \"Open the menu\"");
        // An `expect` only reads: the text itself is a fair answer.
        assert_eq!(first(&pay, &["--text", "Place my order"])[0], "--text \"Place order\"");
        // One button, in the list and in the tree: still one.
        let score =
            |ax: &Value| rank(ax, &wanted(&["click".into(), "--text".into(), "Pay nov".into()]).unwrap(), 1)[0].2;
        let one = serde_json::json!([{"role": "button", "name": "Pay now"}]);
        let both = serde_json::json!([one[0], {"role": "button", "name": "Pay now", "tree": true}]);
        assert_eq!(score(&one), score(&both));
        // Three buttons that say the same: the one with a name of its own comes first.
        let shop = serde_json::json!([
            {"role": "StaticText", "name": "Add to cart"}, {"role": "button", "name": "Add to cart: Blue mug"},
            {"role": "StaticText", "name": "Add to cart"}, {"role": "button", "name": "Add to cart: Desk lamp"},
        ]);
        let words = ["click", "--text", "Add to cart: Green mug"];
        assert_eq!(first(&shop, &words)[0], "--role button --name \"Add to cart: Blue mug\"");
        assert_eq!(quote("Pay $5 \"now\""), "\"Pay \\$5 \\\"now\\\"\"");
        // A button inside a frame comes from the text tree.
        let tree = "page \"\" x\n- button \"Outer\" [ref=7]\n- Iframe:\n  - document [ref=3]:\n    - button \"Subscibe \\\"now\\\"\" [ref=13]\n";
        let nodes = from_tree(tree);
        assert_eq!(nodes[1], serde_json::json!({"role": "button", "name": "Subscibe \"now\"", "tree": true}));
        let want = wanted(&["--role".into(), "button".into(), "--name".into(), "Subscribe \"now\"".into()]).unwrap();
        assert_eq!(rank(&Value::Array(nodes), &want, 3)[0].0, "button \"Subscibe \\\"now\\\"\"");
    }

    #[test]
    fn an_id_that_is_gone_finds_the_new_one() {
        let words = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let name = |s: &str| wanted(&words(s)).and_then(|w| w.name);
        assert_eq!(name("click --selector #addToCart"), Some("add to cart".into()));
        assert_eq!(name("click --selector main>button#pay_now.big:enabled"), Some("pay now".into()));
        assert_eq!(name("click --testid qty-101"), Some("qty 101".into()));
        // The id of what holds the element says nothing about the element.
        assert_eq!(name("click --selector #cart>.remove"), None);
        assert_eq!(name("click --selector .card"), None);
        assert!(ids(&words("click --selector .card")).is_none());
        assert!(same_words("#cartCount", "#cart-count") && !same_words("#cart", "#cart-count"));
        assert!(!same_words("#step1", "#step2") && !same_words("#", "."));
        let found = |was: &str, now: &[(&str, &str, bool)]| {
            let one = |(id, role, shown): &(&str, &str, bool)| {
                serde_json::json!({"was": was, "now": id, "selector": format!("#{id}"), "role": role, "name": "",
                    "times": 1, "shown": shown})
            };
            Value::Array(now.iter().map(one).collect())
        };
        let locators = |c: &[(String, String, f64)]| c.iter().map(|c| c.1.clone()).collect::<Vec<_>>();
        let page = [("cart", "link", true), ("add-to-basket", "button", true), ("add-to-cart-form", "form", true)];
        let [near, far] =
            by_id(&found("add-to-cart", &page), &acting(&words("click --selector #add-to-cart")), |_| false);
        assert_eq!(locators(&near), ["--selector #cart", "--selector #add-to-basket"]);
        // The form around the button comes last.
        assert_eq!(locators(&far), ["--selector #add-to-cart-form"]);
        // Another word altogether: what a click can use, first what no test names.
        let page = [
            ("search", "button", true),
            ("submit", "button", true),
            ("old", "button", false),
            ("q", "textbox", true),
            ("total", "span", true),
        ];
        let named = |id: &str| names_id("click --selector \"#search\"\n", id);
        let [near, far] = by_id(&found("go", &page), &acting(&words("click --selector #go")), named);
        assert!(near.is_empty());
        assert_eq!(locators(&far), ["--selector #submit", "--selector #search", "--selector #q", "--selector #total"]);
        let [_, far] = by_id(&found("term", &page), &acting(&words("fill --selector #term x")), named);
        assert_eq!(locators(&far), ["--selector #q"]);
        let [_, far] = by_id(&found("sum", &page), &acting(&words("--selector #sum")), named);
        // A hidden one last: a message can be gone again when the check gives up.
        assert_eq!(locators(&far), ["--selector #submit", "--selector #q", "--selector #total", "--selector #old"]);
        let page = [("data", "script", false), ("skip", "link", false)];
        let [_, far] = by_id(&found("sum", &page), &acting(&words("--selector #sum")), named);
        assert_eq!(locators(&far), ["--selector #skip"]);
        // Another number is another row, however alike the ids are.
        let page = [("add-41", "button", true), ("add-row-40", "button", true)];
        let [near, far] = by_id(&found("add-40", &page), &acting(&words("click --selector #add-40")), named);
        assert_eq!(
            (locators(&near), locators(&far)),
            (vec!["--selector #add-row-40".into()], vec!["--selector #add-41".into()])
        );
        let rows = serde_json::json!([{"role": "button", "name": "Add 41"}, {"role": "button", "name": "Add"}]);
        let near = rank(&rows, &wanted(&words("click --selector #add-40")).unwrap(), 3);
        assert_eq!(locators(&near), ["--role button --name \"Add\""]);
        let tests = "click --testid pay\nclick --testid \"buy\"\nclick --selector '[id=\"go\"]'\nexpect text send";
        assert!(["pay", "buy", "go"].iter().all(|id| names_id(tests, id)));
        assert!(!["pa", "send", "uy", ""].iter().any(|id| names_id(tests, id)));
    }
}
