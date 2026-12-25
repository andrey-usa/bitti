# The benchmark against Playwright Test

Playwright's own example tests, for a to-do list app, run in Playwright Test and in bitti. [The results](https://andrey-usa.github.io/bitti/benchmarks/results.html) are on the website, with how they are measured.

## Run it

You need Linux, Rust, Node, Bun, Python 3 and git, with navigera [checked out beside bitti](../../CONTRIBUTING.md#build-and-test).

Build bitti, then fetch the app, its tests and the newest Playwright Test:

```sh
cargo build --release --locked
python3 bench/todomvc/setup.py --work /tmp/todomvc
```

Let Playwright install the browser that both tools use:

```sh
export PLAYWRIGHT_BROWSERS_PATH=/tmp/todomvc/browsers
(cd /tmp/todomvc/pw && npx playwright install --with-deps chromium)
```

Serve the app, and start:

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory /tmp/todomvc/www &
python3 bench/todomvc/bench.py --work /tmp/todomvc \
    --bitti target/release/bitti --bun "$(command -v bun)" \
    --browser chrome="$(find /tmp/todomvc/browsers -path '*chrome-linux64/chrome')" \
    --browser-dir /tmp/todomvc/browsers --json results.json
```

`gen_docs.py results.json --page page.md` then writes the results as a page like the one on the website.

## What is here

| File | What it does |
|---|---|
| `setup.py` | Fetches the app and Playwright's tests, each from a fixed version, and the newest Playwright Test |
| `bt/` | bitti's copy of the tests: a file for each `describe`, with the shared steps in `common.bt` |
| `playwright.config.ts` | The settings that Playwright's installer writes, for Chromium only and with tracing off |
| `bench.py` | Runs the tools in turns. All 24 tests have to pass each time |
| `memsample.py` | Measures one run: its time, its processor time, and its memory |
| `gen_docs.py` | Writes the benchmark pages and the table in bitti's README from a run on GitHub |
