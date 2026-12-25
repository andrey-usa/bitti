# Variables

`${NAME}` in a step is replaced by a value before the step runs.

<!-- run -->
```bt
# tests/names.bt
base https://navigera.dev
set LAMP = "Desk lamp"

scenario "Values come from many places"
  goto /practice/
  save heading = get text --selector h1
  print "${heading}, ${LAMP}, ${COLOUR:-white}"
```

```console
$ bitti run tests --var COLOUR=green
PASS  tests/names.bt:4  Values come from many places  (64 ms)
  print, line 7:
    Practice shop, Desk lamp, green
1 passed, 0 failed in 261 ms
```

`${COLOUR:-white}` has a value for when nothing else gives one. Without one, a name that nobody has set fails the step. `bitti lint` warns you of it before a run.

## Where a value comes from

The first of these that has the name wins:

1. The values given to the [flow](../guides/share-steps.md) the step is in
2. `save NAME = …` earlier in the scenario
3. The columns of a [data row](../guides/data-rows.md)
4. What `before all` saved
5. `--var NAME=value` on the command line, or `[vars]` in [bitti.toml](config.md)
6. `set NAME = value` in the file
7. The environment

## Names that bitti fills in

| Variable | What it holds |
|---|---|
| `${run.id}` | A text that is new in every run, for data of your own: `ada+${run.id}@example.com` |
| `${scenario.name}` | The name of the scenario |
| `${download.path}`, `${download.name}` | The file that `expect download` found |
| `${exec.stdout}`, `${exec.stderr}`, `${exec.exit}` | What the last `exec` gave |
| `${http.status}`, `${http.body}`, `${http.ms}` | The last answer to an `http` step, and how long it took |

## Secrets

`${secret:NAME}` comes from the environment, or from a file:

```sh
bitti run tests --secrets secrets.env
```

The file has one `NAME=value` on a line. bitti shows the value as `***` everywhere it prints or saves something.

`${totp:NAME}` is the code of an authenticator app at that moment. [Sign in once](../guides/sign-in.md#second-steps) shows how to use it.
