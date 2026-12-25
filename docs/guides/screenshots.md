# Compare screenshots

`expect screenshot` compares the page with a picture you approved before.

<!-- run -->
```bt
# tests/look.bt
base https://navigera.dev

scenario "The practice shop looks right"
  goto /practice/
  expect screenshot practice
```

The first run has nothing to compare with. It takes the picture and fails, so that somebody looks at it:

```console
$ bitti run tests
FAIL  tests/look.bt:3  The practice shop looks right  (1.2 s)
      line 5: expect screenshot practice
      no baseline yet: wrote tests/look.bt.screenshots/practice-linux.png from this run; look at it, keep it with the tests, and run again
      at https://navigera.dev/practice/, title "Practice shop"
      screenshot .bitti/runs/1798176735/look-the-practice-shop-looks-right/screenshot.png
0 passed, 1 failed in 1.4 s
```

Open the picture. When it's right, keep it with your tests in git. From then on the check passes while the page looks the same:

```console
$ bitti run tests
PASS  tests/look.bt:3  The practice shop looks right  (266 ms)
1 passed, 0 failed in 429 ms
```

## When the page looks different

The step fails, and names two pictures: the page as it is now, and one with the differences in red.

If the change is wanted, take the pictures again and look at them before you commit:

```sh
bitti run tests --update-snapshots
```

## Leave out what always changes

Cover a date, an advert or a map with `--mask`:

```bt
  expect screenshot home --mask ".date" --mask "#map"
```

bitti stops animations and hides the text cursor by itself.

Small differences can be allowed:

| Option | What it allows |
|---|---|
| `--max-diff-pixels 100` | This many different pixels |
| `--max-diff-ratio 0.01` | This share of the picture, here one in a hundred |
| `--threshold 0.3` | A bigger difference in colour before a pixel counts. The scale goes from 0 to 1, and 0.2 is the default |

## One element, or the whole page

```bt
  expect screenshot order-form --selector form
  expect screenshot home --full-page
```

> [!NOTE]
> Fonts look different on Linux, macOS and Windows, so each system has pictures of its own: `practice-linux.png` beside `practice-macos.png`. Make the ones for CI on the same system as CI.
