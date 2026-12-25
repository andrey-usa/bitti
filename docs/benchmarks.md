# Benchmark results

The same 24 tests in bitti and in Playwright Test, on the same machine and in the same Chrome. Every number comes from one public CI run: [run 51114108724](https://github.com/andrey-usa/bitti/actions/runs/51114108724), 2026-12-22.

| Measure | bitti | Playwright Test |
|---|---|---|
| All 24 tests | **3.74 s** | 6.93 s |
| The same, one test at a time | **4.94 s** | 8.39 s |
| Processor time | **8.5 s** | 17.4 s |
| Memory of the test runner | **13 MB** | 251 MB |
| Memory of the browser | **395 MB** | 550 MB |

Playwright Test runs on Node and on Bun. This table takes the better of the two each time.

Before you choose, see [where Playwright does better](losses.md).

## In Chrome

With nothing set, each of them runs 2 tests at once on this machine.

<!-- bars -->
| Tool | Time | Processor time | Memory: runner | Memory: browser |
|---|---:|---:|---:|---:|
| bitti 0.7.0 | 3.74 s | 8.5 s | 13 MB | 395 MB |
| Playwright Test 1.66.1 (Bun) | 6.93 s | 17.4 s | 251 MB | 550 MB |
| Playwright Test 1.66.1 (Node) | 7.08 s | 17.9 s | 470 MB | 552 MB |

One test at a time:

<!-- bars -->
| Tool | Time | Processor time | Memory: runner | Memory: browser |
|---|---:|---:|---:|---:|
| bitti 0.7.0 | 4.94 s | 7.7 s | 12 MB | 330 MB |
| Playwright Test 1.66.1 (Bun) | 8.39 s | 14.8 s | 190 MB | 386 MB |
| Playwright Test 1.66.1 (Node) | 8.77 s | 15.3 s | 375 MB | 387 MB |

Playwright starts a process of its own for each worker. bitti runs all of them in one.

## In chrome-headless-shell

This is Chrome's smaller build for servers.

<!-- bars -->
| Tool | Time | Processor time | Memory: runner | Memory: browser |
|---|---:|---:|---:|---:|
| bitti 0.7.0 | 3.06 s | 6.5 s | 13 MB | 255 MB |
| Playwright Test 1.66.1 (Bun) | 4.56 s | 10.3 s | 262 MB | 305 MB |
| Playwright Test 1.66.1 (Node) | 5.11 s | 10.9 s | 471 MB | 305 MB |

One test at a time:

<!-- bars -->
| Tool | Time | Processor time | Memory: runner | Memory: browser |
|---|---:|---:|---:|---:|
| bitti 0.7.0 | 4.33 s | 6.3 s | 13 MB | 207 MB |
| Playwright Test 1.66.1 (Bun) | 6.14 s | 9.1 s | 194 MB | 223 MB |
| Playwright Test 1.66.1 (Node) | 6.55 s | 9.7 s | 373 MB | 225 MB |

## How it's measured

The tests are Playwright's own example, for a to-do list app. bitti's copy has a scenario for each test and a check for each check. A run counts only if all of them pass.

The app is on the same machine, so the network plays no part. Both tools use the same browser program, without a window. Playwright has the settings that its installer writes, with tracing off and Chromium only.

The time is that of the whole command, from start to end. It's the median of 5 runs. The tools take turns, so a slow moment on the machine doesn't hit only one of them. [The run's page](https://github.com/andrey-usa/bitti/actions/runs/51114108724) has every single time.

Memory is the most that was in use at any moment, from 2 more runs. What several processes share counts once. 1 MB is 1024 × 1024 bytes here.

The machine is one of GitHub's (`ubuntu-24.04`, Intel Xeon 6975P-C with 4 cores), with Chrome 161, Node 24.22.3 and Bun 1.5.0. Machines differ from run to run, so compare numbers within one run only.

## Run it yourself

The benchmark runs every Tuesday on GitHub ([its workflow](https://github.com/andrey-usa/bitti/blob/next/.github/workflows/bench.yml)). To run it on your own Linux machine, follow [its guide](https://github.com/andrey-usa/bitti/blob/next/bench/todomvc/README.md).
