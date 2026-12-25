# bitti.toml

Put the options you always use into a file named `bitti.toml`, in the folder where you start bitti.

<!-- run -->
```toml
# bitti.toml
base_url = "https://navigera.dev"
paths = ["tests"]
retries = 1
html = "report.html"
```

```bt
# tests/shop.bt
scenario "The shop opens"
  goto /practice/
  expect title is "Practice shop"
```

```console
$ bitti run
PASS  tests/shop.bt:1  The shop opens  (90 ms)
1 passed, 0 failed in 356 ms
report report.html
```

An option on the command line goes before the file. `--config other.toml` reads another one. A key that bitti doesn't know is an error, so a typing mistake can't go unseen.

## What runs, and where

| Key | What it is |
|---|---|
| `base_url` | The site under test. It goes before `base` in the test files |
| `paths` | The files and folders to run when you name none |
| `secrets` | The file with [passwords and keys](../guides/sign-in.md#keep-passwords-out-of-the-test) |
| `workers` | How many scenarios run at once, or `"auto"` |
| `isolation` | `"browser"` starts one for each worker |
| `retries`, `fail_on_flaky` | [Another try](../guides/flaky-tests.md) for what fails |
| `max_failures`, `forbid_only` | When to stop, and whether `@only` is an error |

## Times

All are in milliseconds.

| Key | What it limits |
|---|---|
| `timeout_ms` | A check. Normally 5000 |
| `wait_ms` | A step that looks for its element. Normally 5000 |
| `scenario_timeout_ms`, `global_timeout_ms` | A scenario, and the whole run |
| `slowmo` | Nothing: it waits this long before each step that acts |

## Browser and app

| Key | What it is |
|---|---|
| `chromium` | The path of the [browser](../concepts/browsers.md) to use |
| `engine` | `"lightpanda"`, or `"chrome"` |
| `headed` | `true` shows the browser |
| `electron`, `electron_args` | [A desktop app](../guides/electron.md) and its arguments |
| `attach` | The port of a browser or an app that is already running |

## Reports

| Key | What it is |
|---|---|
| `html`, `junit`, `cucumber`, `allure` | Where to write [each report](reports.md) |
| `reporters` | A list, such as `["github"]` |
| `trace`, `video` | `"on-failure"`, `"all"` or `"off"` |
| `evidence` | The folder for screenshots and traces |
| `compare_report` | A list, such as `["html", "json"]` |

## Variables

`[vars]` gives values to your [variables](variables.md):

```toml
[vars]
CUSTOMER = "Ada Lovelace"
```

## Start your app

With `[server]`, bitti starts your app before the tests and stops it after them:

```toml
[server]
command = "npm start"
url = "http://localhost:3000"
```

| Key | What it is |
|---|---|
| `command` | What to type to start it |
| `url` | An address that answers once the app is ready |
| `timeout_s` | How long to wait for it, in seconds. Normally 60 |
| `cwd` | The folder to start it in |
| `env` | Variables for it, such as `{ PORT = "3000" }` |
| `reuse` | Whether to use an app that is already running there. Normally `true`, and `false` in CI |

When the app doesn't start, the run ends with 3 and the last lines of its log. All of it is in `.bitti/server.log`.

## One file for several places

An `[env.NAME]` part changes only what is different there:

```toml
base_url = "http://localhost:3000"

[env.staging]
base_url = "https://staging.shop.example"

[env.staging.vars]
CUSTOMER = "Test Customer"
```

`bitti run --env staging` then tests the staging site.

## Environment variables

| Variable | What it does |
|---|---|
| `BITTI_BASE_URL` | The site under test. It goes before `base` in the test files, and after `base_url` and `--base-url` |
| `CI` | Changes [a few things](../guides/ci.md#what-changes-under-ci) for a run with nobody there. Most CI services set it |
| `CHROME_BIN`, `LIGHTPANDA_BIN` | The path of the browser |
| `NAVIGERA_ENGINE` | `lightpanda`, as with `--engine` |
| `HTTPS_PROXY`, `HTTP_PROXY`, `NO_PROXY` | The proxy for [`http` steps](http.md) |
| `BITTI_COMPARA` | The path of compara, for [comparing downloads](../guides/files.md) |
| `BITTI_PAUSE_S` | How many seconds a `pause` lasts when nobody can press Enter. Normally 600, and 0 in CI |
