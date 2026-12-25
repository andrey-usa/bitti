//! The README's first example and its Quick start, run as they are written: the
//! scenario file of a `bt` block (its first line, `# tests/shop.bt`, names the
//! file) is written to a scratch folder, and each `$ bitti …` line of the console
//! block after it runs there, its output (stdout and stderr) compared with the
//! lines under it. The site is the practice shop of the navigera checkout beside
//! this one, served at a free port in place of `https://navigera.dev`. Times are
//! masked: they are the only parts of the output that change from run to run.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_bitti");
const APP: &str = "https://navigera.dev";
const PRACTICE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../navigera/docs-site/home/practice/index.html");

fn chrome() -> bool {
    let found = navigera::browser::resolve_executable_for(None, true).is_some();
    assert!(found || std::env::var_os("BITTI_REQUIRE_BROWSER").is_none(), "no Chrome/Chromium found");
    found
}

/// The practice shop, for as long as the test runs (its styles and pictures
/// aren't served: the scenarios don't look at them).
fn serve() -> String {
    let page = std::fs::read_to_string(PRACTICE).expect("navigera is checked out beside bitti");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = Vec::new();
            let mut buf = [0u8; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => request.extend_from_slice(&buf[..n]),
                }
            }
            let body = if request.starts_with(b"GET /practice/ ") { page.as_str() } else { "" };
            let status = if body.is_empty() { "404 Not Found" } else { "200 OK" };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    base
}

/// A time, `119 ms` or `1.2 s` (bitti prints seconds past one), becomes
/// `<n> <unit>`, in brackets or not, so a slow runner's `1.2 s` matches the
/// README's `119 ms`; a Windows path separator becomes `/`.
fn mask(line: &str) -> String {
    let words: Vec<&str> = line.split(' ').collect();
    let mut out = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let word = words[i];
        let bare = word.trim_start_matches('(');
        let number = !bare.is_empty() && bare.bytes().all(|b| b.is_ascii_digit() || b == b'.');
        let unit = words.get(i + 1).map(|next| (next, next.trim_end_matches([')', ','].as_slice())));
        match unit {
            Some((next, u)) if number && ["ms", "s"].contains(&u) => {
                out.push(format!("{}<n>", &word[..word.len() - bare.len()]));
                out.push(format!("<unit>{}", &next[u.len()..]));
                i += 2;
            }
            _ => {
                out.push(word.replace('\\', "/"));
                i += 1;
            }
        }
    }
    out.join(" ")
}

#[test]
fn a_time_in_seconds_masks_like_one_in_milliseconds() {
    assert_eq!(mask("ok  (1.2 s)"), mask("ok  (119 ms)"));
    assert_eq!(mask("1 passed, 0 failed in 1.4 s"), "1 passed, 0 failed in <n> <unit>");
    assert_eq!(mask("run 3 tests"), "run 3 tests");
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bitti-readme-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The body of the first ``` block of `kind` in `text`, and the text after it.
fn block<'a>(text: &'a str, kind: &str) -> (&'a str, &'a str) {
    let fence = format!("```{kind}\n");
    let open = text.find(&fence).unwrap_or_else(|| panic!("the README has a {kind} block here")) + fence.len();
    let end = open + text[open..].find("```").unwrap();
    (&text[open..end], &text[end..])
}

#[test]
fn the_readme_examples_run_as_written() {
    if !chrome() {
        eprintln!("skipped: no Chrome/Chromium found");
        return;
    }
    let readme = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
        .unwrap()
        // A Windows checkout has CRLF line ends.
        .replace("\r\n", "\n");
    let app = serve();
    let quick = readme.find("\n## Quick start\n").expect("README.md has a Quick start");
    for section in [&readme[..], &readme[quick..]] {
        let (scenario, rest) = block(section, "bt");
        let (caption, body) = scenario.split_once('\n').unwrap();
        let file = caption.strip_prefix("# ").expect("the scenario block's first line names its file");
        assert!(body.contains(APP), "the scenario's base is {APP}");
        let dir = scratch();
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, body.replace(APP, &app)).unwrap();

        let lines: Vec<&str> = block(rest, "console").0.lines().collect();
        let (mut i, mut ran) = (0, 0);
        while i < lines.len() {
            let command = lines[i].strip_prefix("$ ").unwrap_or_else(|| panic!("not a command: {}", lines[i]));
            i += 1;
            let start = i;
            while i < lines.len() && !lines[i].starts_with("$ ") {
                i += 1;
            }
            let expected: Vec<String> = lines[start..i].iter().map(|l| mask(l)).collect();
            let mut words = command.split_whitespace();
            assert_eq!(words.next(), Some("bitti"), "these examples run bitti only: {command}");
            let out = Command::new(BIN).args(words).current_dir(&dir).stdin(Stdio::null()).output().unwrap();
            ran += 1;
            let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
            let got: Vec<String> = text.lines().map(mask).collect();
            assert_eq!(got, expected, "README.md: `{command}` printed {got:?}, not {expected:?}");
        }
        assert!(ran >= 1, "the example ran no command");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
