# Keep pages fast

Say how long a page may take, and the test fails when it gets slower.

<!-- run -->
```bt
# tests/speed.bt
base https://navigera.dev

scenario "The practice shop is quick"
  goto /practice/
  expect lcp < 2.5s
  expect cls < 0.1
  click --text "Add to cart: Desk lamp"
  expect inp < 200ms
```

```console
$ bitti run tests
PASS  tests/speed.bt:3  The practice shop is quick  (113 ms)
1 passed, 0 failed in 335 ms
```

| Check | What it measures |
|---|---|
| `lcp` | When the biggest part of the page is there |
| `fcp` | When the first text or picture shows |
| `cls` | How much the page jumps around while it loads. A score, not a time |
| `inp` | How long the page takes to answer a click or a key. Put it after the steps that click |
| `ttfb` | When the server's answer starts to arrive |
| `load` | When everything has loaded |

Chrome keeps no answer that took less than 104 ms, so a limit for `inp` can't be lower than that.

`lcp` and `cls` are about the whole page, so these checks wait for what it is loading. If a request or a font is still on its way when the step's time is up, the check goes by what is there and prints `checked early`. If the largest picture is missing, it fails.

bitti can't know what a page starts to load later. Wait for that first, with a step such as `expect text "Reviews"`.

The browser measures these itself. [Web Vitals](https://web.dev/articles/vitals) explains them, with the limits a good page keeps. When a check fails, it names the element behind the number.

## Test as a slower device

Your computer is faster than most phones. Slow it down first:

```bt
  set device "Pixel 7"
  set cpu 4
  set network fast-3g
  goto /
  expect lcp < 4s
```

`set cpu 4` makes the processor four times slower.

> [!TIP]
> Machines in CI differ from day to day. Give the limits some room there, or a busy machine will fail your build.

An API has a limit of its own: `expect time < 300ms` under [an `http` step](api-tests.md).
