#!/usr/bin/env python3
"""Run the tests and the commands the docs show, and compare what they print.

  python3 docs-site/examples.py --binary target/release/bitti [PAGE...]
  python3 docs-site/examples.py --binary target/release/bitti --write [PAGE...]
  python3 docs-site/examples.py --binary target/release/bitti --reference [docs]

A page under docs/ takes part when it has a `<!-- run -->` line. It gets an empty
folder of its own. A block whose first line is only a file's name in a comment
(`# tests/shop.bt`) is that file, written there without the line. Every `$ ` line
of the page's ```console blocks is run in that folder, in order, in one shell,
and what it prints must be what the page shows under it. A time (`557 ms`), a
size, a run's folder and a ref may differ, and so may the order in which the
scenarios end; every other number counts. `…` in an output stands for any text,
and a line of its own for any lines. --write puts
what a command prints where the page has a `?` line (`? 12`: its first 12 lines).

Every other ```bt block, on any page, is checked with `bitti lint`: steps alone
are put under a scenario, and the variables they use are set. So is every step in
the first column of a table headed Step or Check.

What the docs write as http://localhost:3000 is navigera's demo shop
(bench/site/server.py in the navigera checkout beside this one, or --navigera
DIR), https://navigera.dev is that checkout's docs-site/home, and
http://localhost:8000 is tests/fixtures/site.py.

In a page, on lines of their own:

  <!-- run: COMMAND -->    run here, and not shown to the reader
  <!-- passes: COMMAND --> the same, and it must succeed: for a test the page
                           shows without running it (a test no command runs is
                           an error)
  <!-- file: NAME -->      the next block is this file (JSON has no comments)
  <!-- not run -->         the next block is only shown: it needs a person, a
                           screen, a service or another system

--reference checks the pages under docs/reference/ against the program: every
command and option of its help, every key of bitti.toml, every step of its own
and every check. With `docs` after it, the examples are run as well: what CI does.

Python 3.9+, standard library only."""
import argparse
import concurrent.futures
import difflib
import os
import pathlib
import queue
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
SHOP, API, SITE = "localhost:3000", "localhost:8000", "https://navigera.dev"  # as the docs write them
MARK = "--examples-done--"
HEREDOC = re.compile(r"<<-?\s*['\"]?(\w+)['\"]?")
REF = re.compile(r"\bref=(\d+)")
SKIP = "…"  # any text
ICON = re.compile(r"\s+net #\d+ GET \d+ Other /favicon\.ico ")  # in a trace, under any step: the browser picks the moment
NAME = re.compile(r"(?:#|//) ((?:[\w@.-]+/)*[\w@.-]+\.\w+)")
ENGINE = re.compile(r"--engine[ =](lightpanda)\b")
# What two runs of one command may print differently.
VARIES = (
    (re.compile(r" *\d+(?:\.\d+)? m?s\b"), r" *\d+(?:\.\d+)? m?s"),  # a trace's times end in one column
    (re.compile(r"\d+(?:\.\d+)? (?:[kMG]i?)?B\b"), r"\d+(?:\.\d+)? (?:[kMG]i?)?B"),
    (re.compile(r"\bruns/\d[\d-]*"), r"runs/\d[\d-]*"),
    (re.compile(r"\bref=\d+"), r"ref=\d+"),
)
ALONE = ("back", "forward", "reload", "tab-close", "pause")  # whole steps of one word
TOP = ("base", "set", "use", "flow", "auth", "before", "after", "step", "scenario")


def answers(url):
    try:
        with urllib.request.urlopen(url, timeout=1):
            return True
    except OSError:
        return False


class Server:
    """A local web server for as long as a page's examples run."""

    def __init__(self, args, path):
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            self.port = s.getsockname()[1]
        self.host = f"localhost:{self.port}"
        self.proc = subprocess.Popen([a.replace("PORT", str(self.port)) for a in args],
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(200):
            if answers(f"http://{self.host}{path}"):
                return
            time.sleep(0.05)
        self.stop()
        raise RuntimeError(f"{args[1]} didn't start")

    def stop(self):
        self.proc.kill()
        self.proc.wait()


class Shell:
    """One bash for a page: variables and the working directory carry over."""

    def __init__(self, env, cwd):
        self.dir = pathlib.Path(tempfile.mkdtemp(prefix="examples-sh-"))
        self.proc = subprocess.Popen(["bash", "--noprofile", "--norc"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT, env=env, cwd=cwd, text=True, encoding="utf-8")
        self.lines = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.proc.stdout:
            self.lines.put(line)

    def run(self, command, timeout=90):
        """What the command printed, and its exit code (None: it didn't end)."""
        file = self.dir / "command"
        file.write_text(command + "\n", encoding="utf-8")
        self.proc.stdin.write(f". {file} </dev/null 2>&1; printf '\\n%s %s\\n' {MARK} $?\n")
        self.proc.stdin.flush()
        out, end = [], time.time() + timeout
        while True:
            try:
                line = self.lines.get(timeout=max(0.1, end - time.time()))
            except queue.Empty:
                return "".join(out) + f"(no end after {timeout} s)", None
            if line.startswith(MARK):
                return re.sub(r"\n\Z", "", "".join(out)).rstrip("\n"), int(line.split()[1])
            out.append(line)

    def stop(self):
        self.proc.kill()
        shutil.rmtree(self.dir, ignore_errors=True)


def parse(text):
    """A page as a list of (kind, ...): its lines as they are, and between them what runs.

    ("run", command), ("passes", command), ("command", command, shown), ("file", name, text), ("steps", text)"""
    out, lines, i, skip, named = [], text.split("\n"), 0, False, None
    while i < len(lines):
        line = lines[i]
        note = re.fullmatch(r"\s*<!-- (run|passes|file): (.*) -->\s*", line)
        fence = re.fullmatch(r"(\s*)(```+)(\w*).*", line)
        out.append(("line", line))
        i += 1
        if note and note.group(1) == "file":
            named = note.group(2)
        elif note:
            out.append(note.groups())
        elif re.fullmatch(r"\s*<!-- not run -->\s*", line):
            skip = True
        elif fence:
            indent, ticks, lang = fence.groups()
            body = []
            while lines[i].strip() != ticks:
                body.append(lines[i])
                i += 1
            if skip:
                out += [("line", x) for x in body]
            elif lang == "console":
                out += commands(body)
            else:
                out += [("line", x) for x in body]
                plain = [x[len(indent):] for x in body]
                first = NAME.fullmatch(plain[0]) if plain else None
                if named or first:
                    out.append(("file", named or first.group(1), "\n".join(plain if named else plain[1:]).lstrip("\n") + "\n"))
                elif lang == "bt":
                    out.append(("steps", "\n".join(plain)))
            out.append(("line", lines[i]))
            i += 1
            skip, named = False, None
    return out


def commands(body):
    """A console block: each `$ ` line with what the page shows under it."""
    out, i = [], 0
    while i < len(body):
        if not body[i].startswith("$ "):
            out.append(("line", body[i]))
            i += 1
            continue
        command = [body[i][2:]]
        end = HEREDOC.search(command[0])
        i += 1
        while (end or command[-1].endswith("\\")) and i < len(body):
            command.append(body[i])
            i += 1
            if end and command[-1].strip() == end.group(1):
                break
        shown = []
        while i < len(body) and not body[i].startswith("$ "):
            shown.append(body[i])
            i += 1
        out.append(("command", "\n".join(command), shown))
    return out


def in_order(lines):
    """Scenarios side by side end in any order: here each stretch of their results sorted by place."""
    out, blocks = [], []
    for line in lines:
        if re.match(r"(?:PASS|FAIL|FLAKY|SKIP) ", line):
            blocks.append([line])
        elif blocks and line.startswith(" "):
            blocks[-1].append(line)
        else:
            out += [x for b in sorted(blocks, key=lambda b: b[0][5:].split("  (")[0]) for x in b] + [line]
            blocks = []
    return out + [x for b in sorted(blocks, key=lambda b: b[0][5:].split("  (")[0]) for x in b]


def pattern(shown):
    """What the page shows, as a pattern: `…` is any text, and what VARIES any of its kind."""
    out = []
    for line in shown:
        if line.strip() == SKIP:
            out.append(r"(?:.*(?:\n|\Z))*?")
            continue
        parts = []
        for piece in line.rstrip().split(SKIP):
            at, built = 0, ""
            found = sorted(((m, any_) for rx, any_ in VARIES for m in rx.finditer(piece)), key=lambda x: x[0].start())
            for m, any_ in found:
                if m.start() >= at:
                    built += re.escape(piece[at:m.start()]) + any_
                    at = m.end()
            parts.append(built + re.escape(piece[at:]))
        out.append(".*".join(parts) + r"[ \t]*(?:\n|\Z)")
    return re.compile("".join(out))


class Page:
    """The folder, the servers and the shell one page's examples run in."""

    def __init__(self, binary, navigera):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="examples-"))
        (self.tmp / "bin").mkdir()
        (self.tmp / "bin" / "bitti").symlink_to(binary)
        self.work = self.tmp / "work"
        self.work.mkdir()
        (self.tmp / "run").mkdir(mode=0o700)
        env = {k: v for k, v in os.environ.items() if k != "CI" and not k.startswith(("NAVIGERA", "BITTI", "GITHUB_"))}
        env.update(PATH=f"{self.tmp / 'bin'}:{env['PATH']}", XDG_RUNTIME_DIR=str(self.tmp / "run"), HOME=str(self.tmp),
                   PS1="", NAVIGERA_SHARED_GRACE_S="1")
        self.servers = [
            (SHOP, Server([sys.executable, str(navigera / "bench/site/server.py"), "--port", "PORT"], "/shop")),
            (API, Server([sys.executable, str(ROOT / "tests/fixtures/site.py"), "--port", "PORT"], "/")),
            (SITE, Server([sys.executable, "-m", "http.server", "PORT", "--bind", "127.0.0.1", "--directory",
                           str(navigera / "docs-site/home")], "/")),
        ]
        self.shell = Shell(env, self.work)

    def there(self, text):
        """Text of the page as this run needs it: the servers where they really are."""
        for name, server in self.servers:
            text = text.replace(name, f"http://{server.host}" if "://" in name else server.host)
        return text

    def back(self, text):
        for name, server in self.servers:
            for host in (server.host, f"127.0.0.1:{server.port}"):
                text = text.replace(f"http://{host}" if "://" in name else host, name)
        return text.replace(str(self.work), "/home/you/project").replace(str(self.tmp), "/home/you")

    def stop(self):
        self.shell.run("bitti navigera sessions --clean --all", 30)
        self.shell.stop()
        for _, server in self.servers:
            server.stop()
        time.sleep(0.1)
        shutil.rmtree(self.tmp, ignore_errors=True)


def run_page(file, binary, navigera, write):
    text = file.read_text(encoding="utf-8")
    if "<!-- run -->" not in text:
        return None
    here = Page(binary, navigera)
    out, problems, refs, count, unrun = [], [], {}, 0, []
    try:
        for kind, what, *rest in parse(text):
            if kind == "line":
                out.append(what)
            elif kind == "file":
                (here.work / what).parent.mkdir(parents=True, exist_ok=True)
                (here.work / what).write_text(here.there(rest[0]), encoding="utf-8")
                if re.search(r"^\s*(?:scenario|Scenario|Example)\b", rest[0], re.M):
                    unrun.append(what)
            elif kind in ("run", "passes"):
                printed, code = here.shell.run(here.there(what))
                if code is None or code and kind == "passes":
                    problems.append(f"{what}\n" + "\n".join("      " + x for x in here.back(printed).split("\n")))
                unrun = [] if "bitti run" in what else unrun
            elif kind == "command":
                shown = rest[0]
                unrun = [] if "bitti run" in what else unrun
                out += ("$ " + what).split("\n")
                engine = ENGINE.search(what)
                if engine and not (os.environ.get(f"{engine.group(1).upper()}_BIN") or shutil.which(engine.group(1))):
                    out += shown
                    continue
                ran = what
                if "navigera " in what:  # the page's refs are the ones this run gave
                    ran = re.sub(r"(?<![\w.=/:-])(\d+)(?![\w.:/-])", lambda m: refs.get(m.group(1), m.group(1)), what)
                printed, _ = here.shell.run(here.there(ran))
                got = [x for x in here.back(printed).split("\n") if not ICON.match(x)] if printed else []
                count += 1
                ask = re.fullmatch(r"\?(?: (\d+))?", "\n".join(shown).strip())
                if ask and write:
                    keep = int(ask.group(1) or len(got))
                    out += got[:keep] + [SKIP] * (len(got) > keep)
                    continue
                out += shown
                if ask:
                    problems.append(f"$ {what}\n      has no output yet: --write puts it in")
                elif not pattern(in_order(shown)).fullmatch("\n".join(in_order(got))):
                    diff = difflib.unified_diff(in_order(shown), in_order(got), "the page", "printed", lineterm="", n=1)
                    problems.append(f"$ {what}\n" + "\n".join("      " + d for d in list(diff)[:40]))
                else:
                    follow(shown, got, refs)
    finally:
        here.stop()
    if unrun:
        problems.append(f"no command runs {', '.join(unrun)}: <!-- passes: bitti run … --> does, unseen")
    if write and "\n".join(out) != text:
        file.write_text("\n".join(out), encoding="utf-8")
    return count, problems


def follow(shown, got, refs):
    """The page's refs, by the line they are on, to the ones this run gave."""
    left = got[:]
    for line in shown:
        mine = REF.findall(line)
        if not mine or SKIP in line:
            continue
        bare = REF.sub("ref=0", line.strip())
        for j, other in enumerate(left):
            if REF.sub("ref=0", other.strip()) == bare:
                refs.update(zip(mine, REF.findall(other)))
                left[j] = ""
                break


def in_tables(text):
    """The steps and checks a page's tables name: the code in the first column of those headed Step or Check."""
    on = False
    for line in text.split("\n"):
        if not line.startswith("|"):
            on = False
        elif re.match(r"\| (?:Step|Check) \|", line):
            on = True
        elif on:
            for step in re.findall(r"`([^`]+)`", re.split(r"(?<!\\)\|", line)[1]):
                if (" " in step or step in ALONE) and not re.match(r"\w+ <\w+>", step):
                    under = {"if": "\n  goto /", "retry": "\n  goto /", "ax": "\n  - button"}
                    word = "ax" if step.startswith("expect ax ") else step.split(" ")[0]
                    yield step.replace("\\|", "|") + under.get(word, "")


def lint_steps(file, binary):
    """Every ```bt block of a page that isn't a whole file, and every step in its tables: does bitti read it?"""
    problems, count = [], 0
    page = file.read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory(prefix="examples-lint-") as tmp:
        for text in [text for kind, text, *_ in parse(page) if kind == "steps"] + list(in_tables(page)):
            if text.startswith("{{#include "):  # a file of the repository: its own tests run it
                continue
            count += 1
            first = next((x for x in text.split("\n") if x.strip() and not x.startswith("#")), "")
            word = first.split(" ")[0]
            top = word in TOP and not (word == "set" and "=" not in first)
            body = text if top else 'scenario "steps"\n' + "\n".join("  " + x for x in text.split("\n"))
            if top and "scenario " not in body:
                body += '\n\nscenario "one"\n  goto /\n'
            for name in sorted(set(re.findall(r"^\s+as (\S+)$", body, re.M)) - set(re.findall(r"^auth (\S+)", body, re.M))):
                body += f"\n\nauth {name}\n  goto /login\n"
            env = dict(os.environ)
            for name in re.findall(r"\$\{(?:secret:|totp:)?(\w+)\}", body):
                env.setdefault(name, "1")
            for name in re.findall(r"(?:--file|--har|--body-file|--json-file|--graphql-file|schema|use|state load) (\S+\.\w+)", body):
                (pathlib.Path(tmp) / name).parent.mkdir(parents=True, exist_ok=True)
                (pathlib.Path(tmp) / name).write_text("", encoding="utf-8")
            test = pathlib.Path(tmp) / "block.bt"
            test.write_text(body + "\n", encoding="utf-8")
            p = subprocess.run([str(binary), "lint", str(test)], capture_output=True, text=True, env=env, cwd=tmp)
            if p.returncode:
                said = (p.stderr + p.stdout).replace(str(test), "block").strip()
                problems.append(f"a block that starts `{first.strip()}`:\n      " + said.replace("\n", "\n      "))
    return count, problems


def reference(binary, source):
    """The reference pages against the program: its help, its settings, its steps and its checks."""
    def ask(*args):
        return subprocess.run([str(binary), *args], capture_output=True, text=True, check=True).stdout

    text = "\n".join(f.read_text(encoding="utf-8") for f in sorted((DOCS / "reference").glob("*.md")))
    problems = []

    def there(word, what):
        if not re.search(r"(?<![\w-])" + re.escape(word) + r"(?![\w-])", text):
            problems.append(f"{what}: `{word}` is on no page under docs/reference/")

    names = re.findall(r"^  ([a-z][a-z-]+)", ask("--help").split("commands:")[1].split("\n\n")[0], re.M)
    for name in names:
        there(f"bitti {name}", "bitti --help")
        if name in ("navigera", "skill"):
            continue
        for flag in sorted(set(re.findall(r"(?<![\w-])--[a-z][a-z0-9-]*", ask(name, "--help")))):
            there(flag, f"bitti {name} --help")
    config = (source / "src/config.rs").read_text(encoding="utf-8")
    for struct in ("Profile", "Server"):
        body = re.search(r"pub struct %s \{(.*?)\n\}" % struct, config, re.S).group(1)
        for key in re.findall(r"^    pub (\w+):", body, re.M):
            there(key, "bitti.toml")
    suite = (source / "src/suite.rs").read_text(encoding="utf-8")
    steps = re.search(r"pub fn parse_words.*?\n\}\n", suite, re.S).group(0)
    for step in re.findall(r'^        Some\("(\w+)"\)', steps, re.M):
        there(step, "a step")
    checks = (source / "src/expect.rs").read_text(encoding="utf-8")
    for const in ("METRICS", "STATES", "A11Y_TAGS"):
        listed = re.search(r"const %s: &\[&str\] =\s*&\[(.*?)\];" % const, checks, re.S).group(1)
        for word in re.findall(r'"([\w]+)"', listed):
            there(word, "a check")
    tools = (DOCS / "agents/mcp.md").read_text(encoding="utf-8")
    for tool in re.findall(r'"name": "(bitti_\w+)"', (source / "src/mcp.rs").read_text(encoding="utf-8")):
        if f"`{tool}`" not in tools:
            problems.append(f"bitti mcp: `{tool}` is not on docs/agents/mcp.md")
    subjects = re.search(r"expect what\? \(([^)]*)\)", checks).group(1)
    for word in re.findall(r"[a-z]+", subjects.replace("a target", "").replace("${var}", "")):
        there(word, "a check")
    return problems


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--binary", required=True, help="the bitti to run")
    ap.add_argument("--navigera", default=str(ROOT.parent / "navigera"), help="its checkout (default: beside this one)")
    ap.add_argument("--write", action="store_true", help="put what a command prints where the page has `?`")
    ap.add_argument("--reference", action="store_true", help="check the reference against the program; with no page named, only that")
    ap.add_argument("--jobs", type=int, default=4, help="pages run at once (default 4)")
    ap.add_argument("pages", nargs="*", help="pages, or folders of them (default: docs)")
    a = ap.parse_args()
    binary, navigera = pathlib.Path(a.binary).resolve(), pathlib.Path(a.navigera).resolve()
    bad = 0
    if a.reference:
        problems = reference(binary, ROOT)
        for p in problems:
            print(f"reference: {p}")
        print(f"reference: {len(problems)} missing" if problems else "reference: every command, option, setting, step and check is there")
        bad += len(problems)
        if not a.pages:
            sys.exit(1 if bad else 0)
    if not (navigera / "bench/site/server.py").is_file():
        ap.error(f"no navigera checkout at {navigera}: name it with --navigera")
    named = [pathlib.Path(p).resolve() for p in a.pages] or [DOCS]
    pages = [page for p in named for page in (sorted(p.rglob("*.md")) if p.is_dir() else [p])]
    for page in pages:
        if not page.is_file():
            ap.error(f"there is no page {page}; name it from here, like docs/guides/mock.md")
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as pool:
        results = list(pool.map(lambda page: run_page(page, binary, navigera, a.write), pages))
        blocks = list(pool.map(lambda page: lint_steps(page, binary), pages))
    commands = checked = 0
    for page, ran, (steps, wrong) in zip(pages, results, blocks):
        count, problems = ran or (0, [])
        problems = problems + wrong
        bad += len(problems)
        commands, checked = commands + count, checked + steps
        if not count and not steps:
            continue
        what = " and ".join(f"{n} {word}{'s' * (n != 1)}" for n, word in ((count, "command"), (steps, "block")) if n)
        name = page.relative_to(ROOT) if ROOT in page.parents else page
        print(f"{name}: {what}, " + (f"{len(problems)} not as shown" if problems else "all as shown"))
        for p in problems:
            print("  " + p)
    # A run that found nothing has checked nothing.
    if not commands + checked:
        ap.error("no page there has an example")
    print(f"{len(pages)} pages: {commands} commands run, {checked} more blocks of steps checked, " + (f"{bad} not as shown" if bad else "all as shown"))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
