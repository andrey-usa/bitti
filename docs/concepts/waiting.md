# How bitti waits

You never write a `sleep`. Every step and every check waits by itself, and goes on as soon as it can.

<!-- run -->
```bt
# tests/late.bt
base http://localhost:8000

scenario "The page takes a moment"
  goto /late?ms=1200
  expect text ready
```

```console
$ bitti run tests
PASS  tests/late.bt:3  The page takes a moment  (1.2 s)
1 passed, 0 failed in 1.4 s
```

The text shows up after 1.2 seconds. The check sees it then, and the test ends.

## What waits for what

| Step | It goes on when |
|---|---|
| `goto` | The page has loaded |
| `click`, `check`, `hover` | The element is there, can be seen, stands still, and nothing covers it |
| `fill`, `select` | The field is there and can be changed |
| `expect` | The check holds |
| `http` | The answer has arrived |
| `retry` | All steps under it have passed |

After a click, bitti also waits for the page to react: for the new page when the click opens one, or for the requests that the click set off.

## How long

Each of them waits up to 5 seconds, `goto` up to 35 and `expect download` up to 30. Then the step fails.

| To change it | Write |
|---|---|
| For one step or check | `--timeout-ms 20000` on its line |
| For all checks in a run | `bitti run tests --timeout-ms 10000` |
| For the steps that act | `bitti run tests --wait-ms 10000` |
| For one slow scenario | The tag `@slow`: its checks get three times as long |
| For a whole scenario, or a whole run | `--scenario-timeout-ms`, `--global-timeout-ms` |

A longer limit costs nothing while the tests pass.

## Checks that something is gone

`expect no text "Saving…"` passes at once if the text isn't there *yet*. Check first for something that shows the page is ready:

```bt
  click --text Save
  expect text "Saved"
  expect no text "Saving…"
```

It also passes if the thing was *never* there, for example because its id has a new name. So check first that it is there, then that it is gone:

```bt
  expect --selector "#cookie" visible
  click --text "Accept all"
  expect not --selector "#cookie" visible
```

After a rename, the first check fails, and [`bitti fix`](../guides/fix-a-test.md#when-an-id-was-renamed) shows you the new id. `bitti lint` has a note for each check that would pass without its id, if no other step needs that id.

Something that only flashes by, such as a spinner, may be gone before you can check it. Check for what comes after it instead.

## When you must wait yourself

- `wait --text "Ready"` waits for a text, as `expect` does, but isn't a check.
- `wait --ms 500` waits half a second. Use it only when nothing on the page tells you more.
