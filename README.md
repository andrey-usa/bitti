<h1 align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/andrey-usa/bitti/next/docs-site/home/landing/wordmark-dark.svg"><img alt="bitti" src="https://raw.githubusercontent.com/andrey-usa/bitti/next/docs-site/home/landing/wordmark.svg" width="250"></picture></h1>

**Web tests in plain text.** One step on a line, and no code. bitti runs them on real Chrome, and shows you what to change when one fails.

<!-- run -->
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
PASS  tests/shop.bt:3  An order can be placed  (103 ms)
1 passed, 0 failed in 279 ms
```

- **Nothing to wait for by hand.** Each step waits for its element, and each check waits for the page.
- **Failures you can act on.** You see the step, a picture of the page and the elements that come closest. [One command](https://andrey-usa.github.io/bitti/guides/fix-a-test.html) puts the right one into your test.
- **APIs too.** [API tests](https://andrey-usa.github.io/bitti/guides/api-tests.html) are written the same way, and need no browser.
- **Written for you, if you like.** [Click through your site](https://andrey-usa.github.io/bitti/guides/record.html) and bitti writes the steps, or let your [AI agent](https://andrey-usa.github.io/bitti/agents/overview.html) do it. The tests then run without any AI.
- **Gherkin as it is.** [`.feature` files](https://andrey-usa.github.io/bitti/guides/gherkin.html) run beside the others.
- **One native binary.** No Node, no driver, no account, no telemetry. MIT license.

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

bitti uses the Chrome on your computer. On a machine without one, `bitti navigera install-browser` downloads it.

## Quick start

Save the test above as `tests/shop.bt` and run it with `bitti run tests`. It tests a [practice shop](https://navigera.dev/practice/) that is online for this.

Now see what a failure looks like. In the file, write `Order now` in place of `Place order`, and run it again:

<!-- run: sed -i 's/"Place order"/"Order now"/' tests/shop.bt -->
```console
$ bitti run tests
FAIL  tests/shop.bt:3  An order can be placed  (5.2 s)
      line 7: click --text "Order now"
      click text "Order now": no element with text "Order now" within 5000 ms (the screenshot shows the page; a locator such as --role button --name "…" or --label may find it)
      at https://navigera.dev/practice/, title "Practice shop"
      nearest on the page:
        1. button "Place order"   --role button --name "Place order"   0.44
      fix: bitti fix tests/shop.bt:7 --use 1
      screenshot .bitti/runs/1798179954/shop-an-order-can-be-placed/screenshot.png
0 passed, 1 failed in 5.4 s
$ bitti fix tests/shop.bt:7 --use 1
tests/shop.bt:7
  - click --text "Order now"
  + click --role button --name "Place order"
```

To test your own site, put its address after `base`. Or use the site by hand, and bitti writes the steps:

```sh
bitti record http://localhost:3000 --out tests/order.bt
```

[Your first test](https://andrey-usa.github.io/bitti/start/tutorial.html) goes through all of this step by step.

## For AI agents

| Your agent | What to add |
|---|---|
| Runs shell commands: Claude Code, Codex, Gemini CLI and others | [The skill](https://andrey-usa.github.io/bitti/agents/skill.html): `bitti skill` prints it |
| Takes its tools over MCP: Cursor, VS Code, Claude Desktop and others | [The MCP server](https://andrey-usa.github.io/bitti/agents/mcp.html): `bitti mcp` |

The agent tries the steps in a browser, bitti writes them down as a test, and the test then runs without the agent. An agent can read these docs as markdown: [llms.txt](https://andrey-usa.github.io/bitti/llms.txt) lists every page.

## Benchmarks

The same 24 tests for a to-do list app in both tools, on the same machine and in the same Chrome ([run 51114108724](https://github.com/andrey-usa/bitti/actions/runs/51114108724), 2026-12-22):

| Tool | Time | Processor time | Memory: runner | Memory: browser |
|---|---:|---:|---:|---:|
| bitti 0.7.0 | 3.74 s | 8.5 s | 13 MB | 395 MB |
| Playwright Test 1.66.1 (Bun) | 6.93 s | 17.4 s | 251 MB | 550 MB |
| Playwright Test 1.66.1 (Node) | 7.08 s | 17.9 s | 470 MB | 552 MB |

[All results, and how they are measured](https://andrey-usa.github.io/bitti/benchmarks/results.html) · [Where Playwright does better](https://andrey-usa.github.io/bitti/benchmarks/losses.html)

## Documentation

<!-- Written by docs-site/build.py from docs-site/site.toml: edit that, then run it with --write. -->

All of it is at [andrey-usa.github.io/bitti](https://andrey-usa.github.io/bitti/):

- [Start](https://andrey-usa.github.io/bitti/#start): install it, and test a practice shop.
- [Guides](https://andrey-usa.github.io/bitti/#guides): one for each task, such as signing in, mocking a server, testing an API or running in CI.
- [Concepts](https://andrey-usa.github.io/bitti/#concepts): how a run works, how bitti waits, and how to name an element.
- [Reference](https://andrey-usa.github.io/bitti/#reference): the test file, every step and check, every option, the reports and `bitti.toml`.
- [Agents](https://andrey-usa.github.io/bitti/#agents): let an agent write the tests: the skill, or the MCP server.
- [Benchmarks](https://andrey-usa.github.io/bitti/#benchmarks): time and memory beside Playwright Test, and how steady the tests are.
- [Project](https://andrey-usa.github.io/bitti/#project): what changed, how to build and test it, and how to report a security problem.

## Contributing

Bug reports and pull requests are welcome. [CONTRIBUTING.md](https://github.com/andrey-usa/bitti/blob/next/CONTRIBUTING.md) shows how to build bitti beside navigera, and how to run its tests.

## License

MIT: [LICENSE](https://github.com/andrey-usa/bitti/blob/next/LICENSE). `expect accessible` runs axe-core (Deque Systems), which navigera carries unmodified in its `vendor/axe-core` under the Mozilla Public License 2.0, its licenses beside it.
