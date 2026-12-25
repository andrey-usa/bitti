# Run your tests in CI

In GitHub Actions, one step installs bitti and runs the tests on the machine's Chrome:

```yaml
# .github/workflows/tests.yml
on: [push, pull_request]
jobs:
  tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: andrey-usa/bitti@next
        id: bitti
        with:
          paths: tests
          args: --retries 1 --junit report.xml --html report.html --trace on-failure
      - uses: actions/upload-artifact@v7
        if: failure()
        with:
          name: bitti
          path: |
            report.html
            ${{ steps.bitti.outputs.evidence }}
```

Every failure is marked on its line in the pull request. The last step keeps the report, with the screenshots and traces of what failed.

The action works on Linux, macOS and Windows machines. It takes the latest release of bitti. `version: v0.8.0` picks another one.

## Start your app first

Tell bitti how to start it, and it waits until the app answers:

```toml
# bitti.toml
base_url = "http://localhost:3000"
paths = ["tests"]

[server]
command = "npm start"
url = "http://localhost:3000"
```

`bitti run` then starts the app before the tests and stops it at the end. On your own computer it uses an app that is already running. More in [bitti.toml](../reference/config.md).

## Any other CI

Install bitti with any of [these commands](../start/install.md), then run it:

```sh
pip install bitti
bitti run tests --junit report.xml
```

The command ends with 0 when everything passed, and with 1 when a test failed. On a machine without Chrome, run `bitti navigera install-browser` first.

## Split a long run over machines

`--shard 1/3` runs a third of the scenarios. Start three machines, and let each keep its results:

```sh
bitti run tests --shard 1/3 --reporter jsonl > shard-1.jsonl
```

When all are done, collect the files in one folder and join them:

```sh
bitti merge shards --junit report.xml --html report.html
```

## What changes under CI

bitti sees that it runs in CI by the variable `CI`, which nearly every service sets:

- A test tagged `@only` is an error, so one that you forgot to untag can't hide the rest.
- A `pause` step doesn't stop the run, because nobody is there to press Enter. `handoff` needs a screen, and fails at once on a machine without one.
- `[server]` always starts a new app.
