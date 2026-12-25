<h1 align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/andrey-usa/bitti/next/docs-site/home/landing/wordmark-dark.svg"><img alt="bitti" src="https://raw.githubusercontent.com/andrey-usa/bitti/next/docs-site/home/landing/wordmark.svg" width="250"></picture></h1>

**Web tests in plain text.** One step on a line, and no code. bitti runs them
on real Chrome, and shows you what to change when one fails.

```bt
# tests/shop.bt
base https://navigera.dev

scenario "An order can be placed"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  fill --label Name "Ada Lovelace"
  click --text "Place order"
  expect text "Thank you, Ada Lovelace"
```

```console
$ bitti run tests
PASS  tests/shop.bt:3  An order can be placed  (156 ms)
1 passed, 0 failed in 0.5 s
```

- **Nothing to wait for by hand.** Each step waits for its element, and each
  check waits for the page.
- **Failures you can act on.** You see the step, a picture of the page and the
  elements that come closest.
  [One command](https://andrey-usa.github.io/bitti/guides/fix-a-test.html)
  puts the right one into your test.
- **APIs too.** [API tests](https://andrey-usa.github.io/bitti/guides/api-tests.html)
  are written the same way, and need no browser.
- **Written for you, if you like.**
  [Click through your site](https://andrey-usa.github.io/bitti/guides/record.html)
  and bitti writes the steps, or let your
  [AI agent](https://andrey-usa.github.io/bitti/agents/overview.html) do it.
  No model runs while your tests do.
- **Gherkin as it is.**
  [`.feature` files](https://andrey-usa.github.io/bitti/guides/gherkin.html)
  run beside the others.
- **One native binary.** No Node, no driver, no account, no telemetry. MIT
  license.

[![CI](https://github.com/andrey-usa/bitti/actions/workflows/ci.yml/badge.svg)](https://github.com/andrey-usa/bitti/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/@getbitti/bitti.svg)](https://www.npmjs.com/package/@getbitti/bitti)
[![PyPI](https://img.shields.io/pypi/v/bitti.svg)](https://pypi.org/project/bitti/)

## Install

Every channel brings the same finished program:

| Channel | Command |
|---|---|
| pip / uv | `pip install bitti` · `uv tool install bitti` |
| npm | `npm install -g @getbitti/bitti` |
| Homebrew | `brew install andrey-usa/tap/bitti` |
| Scoop | `scoop bucket add andrey-usa https://github.com/andrey-usa/scoop-bucket` then `scoop install bitti` |
| By hand | Download the archive for your system from the [latest release](https://github.com/andrey-usa/bitti/releases/latest) |

bitti uses the Chrome on your computer. On a machine without one,
`bitti navigera install-browser` downloads it.

## Quick start

Save this as `tests/shop.bt`. It tests a practice shop that is online for this:

```bt
# tests/shop.bt
base https://navigera.dev

scenario "A lamp goes into the cart"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  expect text "In your cart: 1 item"
```

Run the folder:

```console
$ bitti run tests
PASS  tests/shop.bt:3  A lamp goes into the cart  (125 ms)
1 passed, 0 failed in 696 ms
```

To test your own site, put its address after `base`.
[Your first test](https://andrey-usa.github.io/bitti/start/tutorial.html) goes
on from here: a form, a failure, and how bitti repairs it.

## For AI agents

| Your agent | What to add |
|---|---|
| Runs shell commands: Claude Code, Codex, Gemini CLI and others | [The skill](https://andrey-usa.github.io/bitti/agents/skill.html): `bitti skill` prints it |
| Takes its tools over MCP: Cursor, VS Code, Claude Desktop and others | [The MCP server](https://andrey-usa.github.io/bitti/agents/mcp.html): `bitti mcp` |

The agent tries the steps in a browser, bitti writes them down as a test, and
the test then runs without the agent. An agent can read these docs as markdown:
[llms.txt](https://andrey-usa.github.io/bitti/llms.txt) lists every page.

## Benchmarks

Playwright's own TodoMVC suite (`demo-todo-app.spec.ts`, 24 tests) and its one-to-one bitti port, on the same local app and the same browser binary, headless, every run passing all 24 tests, on GitHub's `ubuntu-24.04` (AMD EPYC 7763 64-Core Processor, 4 cores, 15 GB), [bench run 45478008828](https://github.com/andrey-usa/bitti/actions/runs/45478008828), 2026-11-24, on Chrome for Testing 159.0.8154.6:

| tool | workers | time, median (range) | CPU | runner memory | browser memory |
|---|---|---|---|---|---|
| **each tool's default workers** | | | | | |
| bitti 0.4.0 | 2 | **5.47 s** (5.41-5.53) | 13.0 s | 15 MiB | 1,020 MiB |
| Playwright Test 1.65.1, Node 24.22.3 | 2 | 10.85 s (10.81-10.90) | 27.1 s | 759 MiB | 2,098 MiB |
| Playwright Test 1.65.1, Bun 1.4.5 | 2 | 10.23 s (10.19-10.37) | 25.6 s | 368 MiB | 2,095 MiB |
| **one worker each** | | | | | |
| bitti 0.4.0 | 1 | **6.86 s** (6.79-6.88) | 11.5 s | 14 MiB | 721 MiB |
| Playwright Test 1.65.1, Node 24.22.3 | 1 | 12.51 s (12.35-14.52) | 23.3 s | 471 MiB | 1,060 MiB |
| Playwright Test 1.65.1, Bun 1.4.5 | 1 | 11.92 s (11.91-11.95) | 22.2 s | 251 MiB | 1,065 MiB |

Time is the whole command, the median of 5 runs taken in turns; CPU is user and system time of every process. Runner memory is bitti's own process, or Playwright's node or bun processes; browser memory is every browser process; each is its peak RSS, median of the runs.

Playwright did better than bitti by more than 2% on no measure in this run.

chrome-headless-shell, PSS, every run and the method: [Benchmarks](https://andrey-usa.github.io/bitti/benchmarks/results.html).

## Documentation

<!-- Written by docs-site/build.py from docs-site/site.toml: edit that, then run it with --write. -->

The docs site, https://andrey-usa.github.io/bitti/, has the same parts for every tool:

- **Start:** [Install](https://andrey-usa.github.io/bitti/start/install.html) · [Quick start](https://andrey-usa.github.io/bitti/start/quick-start.html) · [Worked examples](https://andrey-usa.github.io/bitti/start/tutorial.html)
- **Guides:** [Test an API without a browser](https://andrey-usa.github.io/bitti/guides/api-tests.html) · [Run Gherkin feature files](https://andrey-usa.github.io/bitti/guides/gherkin.html) · [Run bitti in GitHub Actions or a container](https://andrey-usa.github.io/bitti/guides/ci.html)
- **Concepts:** [Flows, sign-ins and hooks](https://andrey-usa.github.io/bitti/concepts/flows.html)
- **Reference:** [The .bt format](https://andrey-usa.github.io/bitti/reference/format.html) · [Checks: expect](https://andrey-usa.github.io/bitti/reference/checks.html) · [Checks: soft, ax and screenshots](https://andrey-usa.github.io/bitti/reference/checks-soft.html) · [Running](https://andrey-usa.github.io/bitti/reference/running.html) · [Reports and evidence](https://andrey-usa.github.io/bitti/reference/reports.html) · [Failures and fixes](https://andrey-usa.github.io/bitti/reference/failures.html) · [Config: bitti.toml](https://andrey-usa.github.io/bitti/reference/config.html) · [bitti --help](https://andrey-usa.github.io/bitti/reference/help.html)
- **Agents:** [For AI agents](https://andrey-usa.github.io/bitti/agents/overview.html) · [Skill](https://andrey-usa.github.io/bitti/agents/skill.html)
- **Benchmarks:** [Results](https://andrey-usa.github.io/bitti/benchmarks/results.html) · [Where bitti is not ahead](https://andrey-usa.github.io/bitti/benchmarks/losses.html) · [The 40-scenario suite](https://andrey-usa.github.io/bitti/benchmarks/suite40.html)
- **Project:** [Changelog](https://andrey-usa.github.io/bitti/project/changelog.html) · [Contributing](https://andrey-usa.github.io/bitti/project/contributing.html) · [Security](https://andrey-usa.github.io/bitti/project/security.html)

For agents: [llms.txt](https://andrey-usa.github.io/bitti/llms.txt) lists every page as markdown, and [llms-full.txt](https://andrey-usa.github.io/bitti/llms-full.txt) is the whole site in one file.

## Contributing

Bug reports and pull requests are welcome.
[CONTRIBUTING.md](https://github.com/andrey-usa/bitti/blob/next/CONTRIBUTING.md)
shows how to build bitti beside navigera, and how to run its tests.

## License

MIT: [LICENSE](https://github.com/andrey-usa/bitti/blob/next/LICENSE).
`expect accessible` runs axe-core (Deque Systems), which navigera carries
unmodified in its `vendor/axe-core` under the Mozilla Public License 2.0, its
licenses beside it.
