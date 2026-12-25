# Control the time

A session that ends after 15 minutes takes 15 minutes to test, unless you move the clock yourself.

<!-- run -->
```bt
# tests/session.bt
base http://localhost:8000

scenario "The session ends after 15 minutes"
  clock install --time 2026-03-02T08:00:00 --paused
  goto /expiry
  expect text "Today 2026-03-02"
  clock run-for 14:59
  expect text "Signed in"
  clock run-for 1s
  expect text "Session expired"
```

```console
$ bitti run tests
PASS  tests/session.bt:3  The session ends after 15 minutes  (64 ms)
1 passed, 0 failed in 341 ms
```

Put `clock install` before the `goto`. The page then sees your time in its dates, its timers and its animations. The next scenario starts on real time again.

| Step | What it does |
|---|---|
| `clock install` | Takes over the clock, from now on |
| `clock install --time 2026-12-24T18:00:00` | The same, starting at that moment. `--paused` keeps it there |
| `clock run-for 15m` | Moves on, and fires every timer on the way in its order. `90s` and `14:59` work too |
| `clock fast-forward 2h` | Jumps ahead, as when a laptop wakes up: each timer that is due fires once |
| `clock pause-at 2026-12-31T23:59:50` | Moves to that moment and stops |
| `clock resume` | Lets the time run again |
| `clock set 2026-07-01` | Changes the date the page sees, and leaves its timers alone |

> [!NOTE]
> Only the page's clock moves. Your server still has the real time, so a cookie or token that the server checks ends when it would.

## Another time zone

```bt
  set timezone Asia/Tokyo
  set locale ja-JP
  goto /
```
