#!/usr/bin/env python3
"""Write bitti's benchmark pages from one TodoMVC bench run.

    gen_docs.py RUN_ID | results.json [--readme README.md]
                [--page docs/benchmarks.md] [--losses docs/losses.md]
                [--summary summary.md]

RUN_ID: the run's `bench json i/N` notices are joined back into its results
through the checks API (no token, no artifact download); a path reads a file
bench.py --json wrote. Writes README.md's `## Benchmarks`, the page with all
results and the page with what Playwright did better; `--summary` is the page
with every single run's time, for the run's own page on GitHub. No number in
them is typed by hand.
"""
import json
import os
import re
import sys
import urllib.request

REPO = "andrey-usa/bitti"
SITE = "https://andrey-usa.github.io/bitti/"
BLOB = f"https://github.com/{REPO}/blob/next/"
TIE = 0.02  # closer than 2% is a tie, not a loss: about what the same run varies by
# The measures, as (name, its number in a row, how it is written).
MEASURES = {
    "time": ("Time", lambda r: r["wall_s"]["median"], lambda x: f"{x:.2f} s"),
    "cpu": ("Processor time", lambda r: r["cpu_s"], lambda x: f"{x:.1f} s"),
    "runner": ("Memory: runner", lambda r: r["pss_mib"]["runner"], lambda x: f"{x:,.0f} MB"),
    "browser": ("Memory: browser", lambda r: r["pss_mib"]["browser"], lambda x: f"{x:,.0f} MB"),
}
BROWSERS = {"chrome": "Chrome", "chrome-headless-shell": "chrome-headless-shell"}
WORKERS = {"default": "with nothing set", "serial": "one test at a time"}


def fetch(run):
    api = f"https://api.github.com/repos/{REPO}"

    def get(url):
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "gen_docs"})) as r:
            return json.load(r)

    parts, total = {}, 0
    for job in get(f"{api}/actions/runs/{run}/jobs?per_page=100")["jobs"]:
        for n in get(f"{api}/check-runs/{job['id']}/annotations?per_page=100"):
            m = re.fullmatch(r"bench json (\d+)/(\d+)", n.get("title") or "")
            if m:
                parts[int(m.group(1))] = n["message"].strip()
                total = int(m.group(2))
    if not total or sorted(parts) != list(range(1, total + 1)):
        sys.exit(f"run {run}: no complete `bench json` notices ({sorted(parts)} of {total})")
    doc = json.loads("".join(parts[i] for i in range(1, total + 1)))
    doc["run_id"] = doc.get("run_id") or str(run)
    return doc


def main():
    args = sys.argv[1:]
    opts = {}
    for flag in ("--readme", "--page", "--losses", "--summary"):
        if flag in args:
            i = args.index(flag)
            opts[flag] = args[i + 1]
            del args[i:i + 2]
    if not args:
        sys.exit(__doc__)
    if os.path.exists(args[0]):
        with open(args[0], encoding="utf-8") as f:
            doc = json.load(f)
    else:
        doc = fetch(args[0])
    run = doc.get("run_id")
    if not run:
        sys.exit("these results name no run: the docs cite one for every number")
    v, env, tests = doc["versions"], doc["env"], doc["tests"]
    link, date = f"[run {run}](https://github.com/{REPO}/actions/runs/{run})", doc["generated_utc"][:10]
    names = {"bitti": v["bitti"] or "bitti",
             "playwright-node": f"Playwright Test {v['playwright']} (Node)",
             "playwright-bun": f"Playwright Test {v['playwright']} (Bun)"}
    chrome = re.search(r"\d+", v["browsers"]["chrome"]).group(0)

    def rows(browser, group):
        found = [r for r in doc["rows"] if r["browser"] == browser and r["group"] == group]
        return sorted(found, key=lambda r: r["wall_s"]["median"])

    def value(measure, row):
        return MEASURES[measure][2](MEASURES[measure][1](row))

    def table(browser, group):
        return ["| Tool | " + " | ".join(m[0] for m in MEASURES.values()) + " |", "|---|" + "---:|" * len(MEASURES),
                *(f"| {names[r['tool']]} | " + " | ".join(value(m, r) for m in MEASURES) + " |" for r in rows(browser, group))]

    def pair(browser, group, measure):
        """bitti's row, and the one of Playwright's (on Node or Bun) that did better."""
        rs, of = rows(browser, group), MEASURES[measure][1]
        return next(r for r in rs if r["tool"] == "bitti"), min((r for r in rs if r["tool"] != "bitti"), key=of)

    def ahead(a, b):
        return a < b * (1 - TIE)

    summary = ["| Measure | bitti | Playwright Test |", "|---|---|---|"]
    for what, group, measure in ((f"All {tests} tests", "default", "time"), ("The same, one test at a time", "serial", "time"),
                                 ("Processor time", "default", "cpu"), ("Memory of the test runner", "default", "runner"),
                                 ("Memory of the browser", "default", "browser")):
        ours, theirs = pair("chrome", group, measure)
        of = MEASURES[measure][1]
        cells = [value(measure, ours), value(measure, theirs)]
        for i, (a, b) in enumerate(((ours, theirs), (theirs, ours))):
            cells[i] = f"**{cells[i]}**" if ahead(of(a), of(b)) else cells[i]
        summary.append(f"| {what} | {cells[0]} | {cells[1]} |")

    workers = {r["tool"]: r["workers"] for r in rows("chrome", "default")}
    if len(set(workers.values())) == 1:
        at_once = f"With nothing set, each of them runs {workers['bitti']} tests at once on this machine."
    else:
        at_once = "With nothing set, the tools run a different number of tests at once on this machine: " + ", ".join(
            f"{names[t]} {n}" for t, n in workers.items()) + "."
    page = ["# Benchmark results", "",
            f"The same {tests} tests in bitti and in Playwright Test, on the same machine and in the same Chrome. "
            f"Every number comes from one public CI run: {link}, {date}.", "", *summary, "",
            "Playwright Test runs on Node and on Bun. This table takes the better of the two each time.", "",
            "Before you choose, see [where Playwright does better](losses.md).", "",
            "## In Chrome", "", at_once, "", "<!-- bars -->", *table("chrome", "default"), "",
            "One test at a time:", "", "<!-- bars -->", *table("chrome", "serial"), "",
            "Playwright starts a process of its own for each worker. bitti runs all of them in one.", ""]
    if "chrome-headless-shell" in v["browsers"]:
        page += ["## In chrome-headless-shell", "", "This is Chrome's smaller build for servers.", "", "<!-- bars -->",
                 *table("chrome-headless-shell", "default"), "", "One test at a time:", "", "<!-- bars -->",
                 *table("chrome-headless-shell", "serial"), ""]
    page += ["## How it's measured", "",
             "The tests are Playwright's own example, for a to-do list app. bitti's copy has a scenario for each test and a check "
             "for each check. A run counts only if all of them pass.", "",
             "The app is on the same machine, so the network plays no part. Both tools use the same browser program, without a "
             "window. Playwright has the settings that its installer writes, with tracing off and Chromium only.", "",
             f"The time is that of the whole command, from start to end. It's the median of {doc['runs']} runs. The tools take "
             "turns, so a slow moment on the machine doesn't hit only one of them. "
             f"[The run's page](https://github.com/{REPO}/actions/runs/{run}) has every single time.", "",
             f"Memory is the most that was in use at any moment, from {doc['pss_runs']} more runs. What several processes share "
             "counts once. 1 MB is 1024 × 1024 bytes here.", "",
             f"The machine is one of GitHub's (`ubuntu-24.04`, {cpu(env['cpu'])} with {env['cores']} cores), with Chrome {chrome}, "
             f"Node {(v['node'] or '').lstrip('v')} and Bun {v['bun']}. Machines differ from run to run, so compare numbers "
             "within one run only.", "",
             "## Run it yourself", "",
             f"The benchmark runs every Tuesday on GitHub ([its workflow]({BLOB}.github/workflows/bench.yml)). To run it on your "
             f"own Linux machine, follow [its guide]({BLOB}bench/todomvc/README.md).", ""]

    losses = []
    for browser in v["browsers"]:
        for group in ("default", "serial"):
            for measure, (what, of, _) in MEASURES.items():
                ours, theirs = pair(browser, group, measure)
                if ahead(of(theirs), of(ours)):
                    losses.append(f"| {what}, {WORKERS[group]}, in {BROWSERS.get(browser, browser)} | {names[theirs['tool']]}, "
                                  f"{value(measure, theirs)} | {value(measure, ours)} |")
    lose = ["# Where Playwright does better", ""]
    if losses:
        lose += [f"This is every measure in {link} of {date} where Playwright Test was more than 2% better. A smaller "
                 "difference is a tie.", "", "| Measure | Playwright Test | bitti |", "|---|---|---|", *losses, "",
                 "The benchmark runs tests that both tools can run. Playwright also does things that bitti doesn't."]
    else:
        lose += [f"In our benchmark, nowhere: in {link} of {date}, bitti was ahead in time, processor time and memory. If "
                 "Playwright Test had been more than 2% better in one of them, this page would list it.", "",
                 "But that benchmark runs tests that both tools can run. Playwright also does things that bitti doesn't."]
    lose += ["", "## Choose Playwright if you need", "", "| What | Playwright | bitti |", "|---|---|---|",
             "| More browsers | Chromium, Firefox and WebKit, the engine of Safari | [Chrome](concepts/browsers.md), and "
             "Lightpanda for tests that don't look at the page |",
             "| Tests as code | TypeScript, JavaScript, Python, Java or .NET, with every library they have | Plain text. "
             "JavaScript goes in an `eval` step, any other program in [`exec`](guides/programs.md) |",
             "| Tests in your editor | An extension for VS Code | None. Tests are text files, and you run them in a terminal |",
             "| A page to look into a trace | Its Trace Viewer | [`bitti trace`](guides/fix-a-test.md) in the terminal, "
             "and an HTML report |", "",
             "[Playwright's own description](https://github.com/microsoft/playwright#readme) has the full list.", ""]

    readme = ["## Benchmarks", "",
              f"The same {tests} tests for a to-do list app in both tools, on the same machine and in the same Chrome "
              f"({link}, {date}):", "", *table("chrome", "default"), "",
              f"[All results, and how they are measured]({SITE}benchmarks/results.html) · "
              f"[Where Playwright does better]({SITE}benchmarks/losses.html)", ""]

    def write(path, lines):
        with open(path, "w", encoding="utf-8") as f:
            f.write("\n".join(lines))

    if "--readme" in opts:
        with open(opts["--readme"], encoding="utf-8") as f:
            text = f.read()
        start = text.index("## Benchmarks")
        end = text.index("\n## ", start) + 1
        write(opts["--readme"], [text[:start] + "\n".join(readme), text[end:]])
    if "--page" in opts:
        write(opts["--page"], page)
    if "--losses" in opts:
        write(opts["--losses"], lose)
    if "--summary" in opts:
        every = ["## Every run", "", "| Browser | Workers | Tool | Each run's time |", "|---|---|---|---|"]
        for r in doc["rows"]:
            every.append(f"| {BROWSERS.get(r['browser'], r['browser'])} | {r['workers']} | {names[r['tool']]} | "
                         + ", ".join(f"{x:.2f} s" for x in r["wall_s"]["all"]) + " |")
        write(opts["--summary"], [line.replace("](losses.md)", f"]({SITE}benchmarks/losses.html)") for line in page + every] + [""])
    print(f"benchmark docs from run {run}: {len(doc['rows'])} rows, {len(losses)} losses")


def cpu(name):
    """`Intel(R) Xeon(R) 6975P-C` as people write it."""
    return re.sub(r"\((?:R|TM)\)|\s+\d+-Core Processor|\s+CPU\b|\s+@.*", "", name).strip()


if __name__ == "__main__":
    main()
