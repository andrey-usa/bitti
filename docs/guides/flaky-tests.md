# Find a flaky test

A test that sometimes fails is worse than none, because soon nobody believes it. Run it many times, in a different order each time:

<!-- run -->
```bt
# tests/cart.bt
base https://navigera.dev

scenario "A lamp goes into the cart"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  expect text "In your cart: 1 item"

scenario "A mug goes into the cart"
  goto /practice/
  click --text "Add to cart: Blue mug"
  expect text "In your cart: 1 item"
```

```console
$ bitti run tests --repeat 5 --shuffle 7
shuffled with seed 7 (--shuffle 7 runs this order again)
PASS  tests/cart.bt:8  A mug goes into the cart #2  (91 ms)
PASS  tests/cart.bt:8  A mug goes into the cart #3  (156 ms)
PASS  tests/cart.bt:3  A lamp goes into the cart #4  (217 ms)
PASS  tests/cart.bt:3  A lamp goes into the cart #5  (302 ms)
PASS  tests/cart.bt:3  A lamp goes into the cart #2  (159 ms)
PASS  tests/cart.bt:8  A mug goes into the cart #4  (183 ms)
PASS  tests/cart.bt:3  A lamp goes into the cart #1  (165 ms)
PASS  tests/cart.bt:8  A mug goes into the cart #5  (172 ms)
PASS  tests/cart.bt:8  A mug goes into the cart #1  (171 ms)
PASS  tests/cart.bt:3  A lamp goes into the cart #3  (141 ms)
repeats:
      5/5  tests/cart.bt  A lamp goes into the cart
      5/5  tests/cart.bt  A mug goes into the cart
10 passed, 0 failed in 1.3 s
```

At the end each scenario has its count. The number after `--shuffle` is the order: with the same number you get the same order again. Without a number, bitti picks one and prints it.

## Why tests flake

| What you see | What usually helps |
|---|---|
| It fails when it runs after another test | Something is left on the server. Give each test data of its own, with `${run.id}` in the name |
| It fails when others run at the same time | Two tests change the same thing. Tag one `@serial`, and it runs alone |
| A click does nothing | The page wasn't ready for it. `expect` something that shows it is, before the click |
| A number or a date differs | Compare a part of it, or [set the clock](clock.md) |
| It only fails in CI | Look at the [trace](fix-a-test.md#look-at-every-step) of that run |

You never need a `sleep`: each step [waits by itself](../concepts/waiting.md).

## Let a test try again

With `--retries 1`, a scenario that fails runs once more. When it passes then, the run passes, and the scenario is reported as flaky with what went wrong the first time:

```bt
# flaky/status.bt
base http://localhost:8000

scenario "The status page says ok"
  goto /flaky
  expect text ok --timeout-ms 500
```

```console
$ bitti run flaky --retries 1
FLAKY flaky/status.bt:3  The status page says ok  (83 ms, try 2)
      failed first:
        line 5: expect text ok --timeout-ms 500
        expected text "ok" within 500 ms; it isn't on the page
        at http://localhost:8000/flaky, title "t"
        screenshot .bitti/runs/1798176788/status-the-status-page-says-ok/screenshot.png
0 passed, 1 flaky, 0 failed in 784 ms
```

Add `--fail-on-flaky` where a flaky test shouldn't pass at all.
