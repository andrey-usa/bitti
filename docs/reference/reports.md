# Reports

```sh
bitti run tests --html report.html --junit report.xml
```

A run can write several reports at once.

## A page to read

`--html report.html` writes the whole run as one page:

<picture><source media="(prefers-color-scheme:dark)" srcset="../img/report-dark.png"><img src="../img/report.png" width="960" alt="A report: one test failed. It shows the failed step, the closest elements on the page, every step with its time, and the page as it was."></picture>

What failed comes first. The page needs no other files, so you can send it to someone. Two things stay beside it in `.bitti/runs`, and the page links to them: videos, and pictures once it holds 10 MB of them.

With `--trace on-failure`, each step opens to show the page, its console and its requests at that moment.

## For other programs

| Option | Who reads it |
|---|---|
| `--junit report.xml` | Nearly every CI service |
| `--allure allure-results` | Allure. `allure generate allure-results` builds its report |
| `--cucumber cucumber.json` | Tools for Cucumber's results. Only `.feature` files are in it |
| `--reporter github` | GitHub marks each failure on its line in the pull request. In GitHub Actions this is on by itself |
| `--reporter jsonl` | Your own scripts, and [`bitti merge`](commands.md#bitti-merge) |

## A line of JSON for each test

`--reporter jsonl` prints one as soon as a scenario is done:

<!-- run -->
```bt
# tests/order.bt
base https://navigera.dev

scenario "The mug is on sale"
  goto /practice/
  save price = get text --selector ".goods b"
  expect ${price} is "$14"
```

```console
$ bitti run tests --reporter jsonl | jq -c 'select(.event == "scenario") | {name, status, saved}'
{"name":"The mug is on sale","status":"passed","saved":{"price":"$14"}}
```

| Field | What is in it |
|---|---|
| `status` | `passed`, `failed`, `flaky` or `skipped` |
| `file`, `line`, `name`, `tags` | Which scenario it was |
| `ms`, `attempt`, `worker` | How long it took, on which try, and on which worker |
| `saved` | What it kept with `save` |
| `failure` | `null`, or the `line`, `step`, `message`, `url`, `title`, `note` and `screenshot`. `nearest` lists the closest elements |

The last line has `"event":"summary"` and the counts.

## Only what the tests saved

`--json` prints it at the end, as one object, for the next step of a script:

```console
$ bitti run tests --json
PASS  tests/order.bt:3  The mug is on sale  (56 ms)
1 passed, 0 failed in 248 ms
{"The mug is on sale":{"price":"$14"}}
```

## What a run keeps

| Option | What it keeps |
|---|---|
| `--trace on-failure` | [Every step](../guides/fix-a-test.md#look-at-every-step) of what failed. `all` keeps it for the others too |
| `--video on-failure` | A film of what failed, in `video/index.html` |
| `--evidence out` | The same files as always, in the folder `out` instead of `.bitti/runs/<time>` |
| `--compare-report json` | How to report on [compared downloads](../guides/files.md): `html`, `json`, `rows` or `none` |
