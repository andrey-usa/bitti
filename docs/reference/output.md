# What a run prints

Each scenario gets a line as soon as it's done, and the run ends with a count.

<!-- run -->
```bt
# tests/order.bt
base https://navigera.dev

before each
  goto /practice/

scenario "A lamp goes into the cart"
  click --text "Add to cart: Desk lamp"
  expect text "In your cart: 1 item"

scenario "An order can be placed"
  click --text "Add to cart: Desk lamp"
  click --text "Place order"
  expect text "Thank you" --timeout-ms 500

scenario "An order can be tracked" @skip
  expect text "On its way"
```

```console
$ bitti run tests
SKIP  tests/order.bt:15  An order can be tracked  (@skip)
PASS  tests/order.bt:6  A lamp goes into the cart  (144 ms)
FAIL  tests/order.bt:10  An order can be placed  (715 ms)
      line 13: expect text "Thank you" --timeout-ms 500
      expected text "Thank you" within 500 ms; it isn't on the page
      at https://navigera.dev/practice/, title "Practice shop"
      note: the step at line 12 (click --text "Place order"): the browser did not submit the form: "Name": Please fill out this field. Fill in that field, then submit again
      screenshot .bitti/runs/1798177777/order-an-order-can-be-placed/screenshot.png
1 passed, 1 skipped, 1 failed in 1.1 s
```

| Word | What happened |
|---|---|
| `PASS` | Every step and check held |
| `FAIL` | A step failed. The lines below say which one, and why |
| `FLAKY` | It failed first, and passed when [it ran again](../guides/flaky-tests.md#let-a-test-try-again) |
| `SKIP` | It didn't run, because of [its tag](format.md#tags) |

## Under a failure

| Line | What it tells you |
|---|---|
| `line 13:` | The step, and what went wrong |
| `at` | The address and the title of the page at that moment |
| `note:` | A possible cause: a click that changed nothing, a form the browser held back, a page that didn't open, doesn't answer or answered with an error, an error in its script |
| `nearest on the page:` | What comes closest to the element the step looked for. [`bitti fix`](../guides/fix-a-test.md#take-a-suggestion) puts it in |
| `screenshot`, `video` | Where the picture and the film are |

## Exit codes

| Code | What it means |
|---|---|
| 0 | Everything passed |
| 1 | A test failed |
| 2 | A file has a mistake, an option is wrong, there was no test to run, or a report couldn't be written |
| 3 | The browser or [your app](config.md#start-your-app) didn't start |

A flaky test counts as passed, unless you add `--fail-on-flaky`.

## The .bitti folder

bitti keeps its files in `.bitti`, in the folder where you start it. Keep it out of git. You can delete it at any time.

| Inside | What it is |
|---|---|
| `runs/<time>/` | One run's screenshots, traces, videos and downloads |
| `last-run.json` | What failed last, for `bitti fix` and `--last-failed` |
| `timings.json` | How long each scenario took, so that the longest start first |
| `auth/` | [Saved sign-ins](../guides/sign-in.md) |
| `server.log` | What your app printed, when bitti started it |
