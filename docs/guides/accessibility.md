# Check accessibility

`expect accessible` looks for the mistakes that lock people out: pictures without a description, buttons without a name, text too pale to read.

<!-- run -->
```bt
# tests/access.bt
base http://localhost:8000

scenario "Everyone can use the gallery"
  goto /a11y
  expect accessible
```

```console
$ bitti run tests
FAIL  tests/access.bt:3  Everyone can use the gallery  (5.1 s)
      line 5: expect accessible
      expected the page to pass axe (wcag2a, wcag2aa, wcag21a, wcag21aa) within 5000 ms; saw 3 violation(s): button-name (critical, 1: button): Buttons must have discernible text; image-alt (critical, 1: img): Images must have alternative text; html-has-lang (serious, 1: html): <html> element must have a lang attribute
      at http://localhost:8000/a11y, title "t"
      screenshot .bitti/runs/1798176735/access-everyone-can-use-the-gallery/screenshot.png
0 passed, 1 failed in 5.4 s
```

Each finding says what's wrong, how bad it is and which element has it. Like every check, this one tries again for 5 seconds, because the page may still be changing. With `--timeout-ms 0` it looks once.

The rules are built in. They come from [axe-core](https://github.com/dequelabs/axe-core) and cover WCAG 2.0 and 2.1, levels A and AA.

> [!IMPORTANT]
> A program finds only a part of all problems. Use your site with the keyboard and with a screen reader too.

## Check a part, or other rules

```bt
  expect accessible --selector main
  expect accessible --tags wcag2a,wcag2aa,best-practice
  expect accessible --ignore color-contrast
```

`--tags` takes the place of the default set. `--ignore` leaves out rules, for a problem you know about and have planned.

## Check the states too

A menu or a dialog can only be checked while it's open. Do what opens it, then check again:

```bt
  click --text "Your account"
  expect accessible --selector "[role=dialog]"
```
