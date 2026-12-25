//! When a step's element isn't there: what on the page comes closest, as
//! locators the step could use instead. Ranked from navigera's `ax` tree by
//! how alike the names are (letter pairs in common), whether the role is the
//! one asked for or one the step can act on, and whether the page has it
//! once. No model involved.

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

/// The `--role/--name/--text/--label/--placeholder/--testid` a step gave.
pub fn wanted(words: &[String]) -> Option<Wanted> {
    let op = words.first().map(String::as_str).unwrap_or("");
    // An `expect` comes as its target's flags, with no word before them.
    let acts = !op.starts_with("--") && !matches!(op, "get" | "is" | "wait" | "ax" | "screenshot");
    let clicks = matches!(op, "click" | "dblclick");
    let mut w = Wanted { acts, fits: fits(op), clicks, ..Wanted::default() };
    let mut i = 0;
    while i + 1 < words.len() {
        let v = words[i + 1].clone();
        match words[i].as_str() {
            "--role" => w.role = Some(v.to_lowercase()),
            "--name" | "--text" | "--label" | "--placeholder" | "--testid" if w.name.is_none() => w.name = Some(v),
            _ => {}
        }
        i += 1;
    }
    (w.role.is_some() || w.name.is_some()).then_some(w)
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
        if score < 0.35 {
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
        assert_eq!(wanted(&["--selector".into(), "#x".into()]), None);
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
}
