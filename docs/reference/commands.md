# The other commands

Besides [`bitti run`](run.md) there are commands to write, check and repair tests. Each explains itself with `--help`.

| Command | What it does |
|---|---|
| `bitti lint` | Reads the tests without running them |
| `bitti list` | Names the scenarios that would run |
| `bitti record` | Writes a test while you use the site |
| `bitti from-session` | Writes a test from a session in the terminal |
| `bitti fix` | Puts a suggestion into a failing step |
| `bitti trace` | Shows a scenario step by step |
| `bitti merge` | Joins the results of several machines |
| `bitti mcp`, `bitti skill` | [For AI agents](../agents/overview.md) |
| `bitti navigera` | Any command of navigera |

## bitti lint

```sh
bitti lint tests
```

It finds misspelled steps, missing flows and unknown variables in a moment, without a browser. It also finds the files that your steps need and that aren't there, such as one for `upload`.

It ends with 2 when a test has a mistake. An unknown variable is only a warning, because the run may set it. So is a missing file, because a step before may make it.

It has a note for a check that can't notice a renamed id, such as `expect not --selector "#toast" visible` when no other step needs `#toast`. [Checks that something is gone](../concepts/waiting.md#checks-that-something-is-gone) says what to write instead.

## bitti list

`bitti list tests` prints each scenario with its file, line and tags. It takes `--grep`, `--tag` and `--shard` as `run` does, so you can see what they pick.

## bitti record

```sh
bitti record http://localhost:3000 --out tests/order.bt
```

| Option | What it does |
|---|---|
| `--out tests/order.bt` | The file to write. Without it, the test goes to the terminal |
| `--scenario "An order"` | The scenario's name |
| `--extend tests/order.bt` | Goes on from the end of a test you have. `--base-url` and `--secrets` work as for `run` |
| `--headless --for 30` | Records without a window, for 30 seconds |

[Record a test](../guides/record.md) shows how it works.

## bitti from-session

`bitti from-session work --out tests/work.bt` turns the session named `work` into a test. `--scenario` names it.

## bitti fix

| Command | What it does |
|---|---|
| `bitti fix` | Lists what the last run suggests |
| `bitti fix tests/cart.bt:5` | Puts the first suggestion into line 5. `--use 2` takes the second |
| `bitti fix --all` | Does it for every failing step with a good suggestion. `--min 0.8` says how good. [Some steps](../guides/fix-a-test.md#take-a-suggestion) it leaves to you |

## bitti trace

`bitti trace` shows the last run's scenarios that were kept with `--trace`. `bitti trace 7` shows the step on line 7 in full. For an older run, name its folder: `bitti trace .bitti/runs/<time>`.

## bitti merge

`bitti merge shards --junit report.xml --html report.html` joins the results of [several machines](../guides/ci.md#split-a-long-run-over-machines). Each of them ran with `--shard` and `--reporter jsonl`. `--fail-on-flaky` works as for `run`.

## bitti navigera

navigera, the browser behind bitti, is built in. All [its commands](https://navigera.dev/reference/commands.html) work after `bitti navigera`:

```sh
bitti navigera -s work start
bitti navigera -s work goto http://localhost:3000
bitti navigera -s work ax
```

`-s work` names the session. The browser stays open between commands, until `quit` or ten minutes without one.
