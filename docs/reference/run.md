# bitti run

```sh
bitti run tests
```

Runs every test in the files and folders you name, or in the current folder. To keep options for good, put them in [bitti.toml](config.md).

## Choose what runs

| Option | What it does |
|---|---|
| `--grep "cart"` | Only scenarios with this in their name. `--grep-invert` leaves those out |
| `--tag smoke` | Only scenarios with this [tag](format.md#tags). `--tag "smoke and not slow"` combines them |
| `--last-failed` | Only what failed the last time. `--lf` for short |
| `--max-failures 3` | Stops after three failures. `-x` stops after the first |
| `--shard 1/3` | [One part of three](../guides/ci.md#split-a-long-run-over-machines), for several machines |
| `--forbid-only` | A test tagged `@only` is an error. In CI it always is, unless you add `--allow-only` |

## Say where, and with what

| Option | What it does |
|---|---|
| `--base-url http://localhost:3000` | The site under test. It takes the place of `base` in the files |
| `--var NAME=value` | Sets a [variable](variables.md) |
| `--secrets secrets.env` | A file with [passwords and keys](../guides/sign-in.md#keep-passwords-out-of-the-test) |
| `--config other.toml` | Another settings file. `--env staging` picks one of its environments |

## Speed, and tests that try again

| Option | What it does |
|---|---|
| `--workers 4` | Runs four scenarios at once. Also `-j 4`. By default half your processors, at most 8 |
| `--retries 1` | [A scenario that fails](../guides/flaky-tests.md) runs once more |
| `--fail-on-flaky` | One that only passed the second time fails the run |
| `--repeat 20` | Runs every scenario 20 times |
| `--shuffle` | Runs them in a random order. `--shuffle 7` repeats the order number 7 |
| `--isolation browser` | Starts a browser for each worker, where they normally share one |

## How long things may take

| Option | What it does |
|---|---|
| `--timeout-ms 10000` | For a check. Normally 5 seconds |
| `--wait-ms 10000` | For a step that looks for its element. Normally 5 seconds |
| `--scenario-timeout-ms 60000` | For a whole scenario. The step it is at ends then, whatever it waits for |
| `--global-timeout-ms 600000` | For the whole run. What hasn't run by then is counted as not run, and the run fails |

## Watch and look into it

| Option | What it does |
|---|---|
| `--headed` | Shows the browser |
| `--slowmo 500` | Waits half a second before each step that acts |
| `--pause-on-failure` | [Stops at a failure](../guides/fix-a-test.md#watch-it-happen) with the browser open |
| `--watch` | Runs a file again each time you save it |
| `--trace on-failure` | Keeps [every step](../guides/fix-a-test.md#look-at-every-step) of what failed. `all` keeps the others too |
| `--video on-failure` | Keeps a film of it |
| `--update-snapshots` | Takes the [pictures](../guides/screenshots.md) and answers to compare with anew. `--update-screenshots` is the same |

## Choose the browser

| Option | What it does |
|---|---|
| `--chromium /path/to/chrome` | [Another browser](../concepts/browsers.md) than the installed Chrome |
| `--engine lightpanda` | Runs on Lightpanda |
| `--electron ./my-app` | Tests [a desktop app](../guides/electron.md). `--electron-arg=--dev` hands it an argument |
| `--attach 9222` | Uses a browser or an app that is already running |

## Reports

`--html`, `--junit`, `--allure`, `--cucumber`, `--reporter`, `--json`, `--evidence` and `--compare-report` have [a page of their own](reports.md).
