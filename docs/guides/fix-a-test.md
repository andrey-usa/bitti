# Fix a failing test

When a step fails, bitti prints what it looked for, what it found, and where the page was. Often it also has the repair.

<!-- run -->
```bt
# tests/cart.bt
base http://localhost:3000

scenario "A product goes into the cart"
  goto /shop
  click --role button --name "Accept everything"
  click --text "Add to cart"
  expect --selector "#cart-count" text is 1
```

```console
$ bitti run tests
FAIL  tests/cart.bt:3  A product goes into the cart  (5.1 s)
      line 5: click --role button --name "Accept everything"
      click role="button" name="Accept everything": no element with name="Accept everything" role="button" within 5000 ms (0 matched; the screenshot shows the page)
      at http://localhost:3000/shop, title "Shop — Acme Supply"
      nearest on the page:
        1. button "Accept all"   --role button --name "Accept all"   0.63
      fix: bitti fix tests/cart.bt:5 --use 1
      screenshot .bitti/runs/1798176344/cart-a-product-goes-into-the-cart/screenshot.png
0 passed, 1 failed in 5.3 s
```

## Take a suggestion

`nearest on the page` lists what comes closest to the element your step asked for. The number at the end says how close, from 0 to 1. `bitti fix` puts one into the step:

```console
$ bitti fix tests/cart.bt:5
tests/cart.bt:5
  - click --role button --name "Accept everything"
  + click --role button --name "Accept all"
$ bitti run tests
PASS  tests/cart.bt:3  A product goes into the cart  (399 ms)
1 passed, 0 failed in 554 ms
```

| Command | What it does |
|---|---|
| `bitti fix` | Lists every failing step and its suggestions |
| `bitti fix tests/cart.bt:5 --use 2` | Takes the second suggestion |
| `bitti fix --all` | Repairs each failing step whose first suggestion scores 0.6 or more; `--min 0.8` asks for more |

`--all` puts in what nobody has looked at. So it leaves a step alone, and says why, when the suggestion could make it a different test:

- The step is an `expect`.
- The step asks for a role, and the suggestion has another role or another number.
- The suggestion could be the same button of another row ("Add Widget to cart" for "Add Hinge to cart"), or it is one of several that fit.
- The step has no `--role`, and the words of the new name are not the same. The same goes for an id: `cartCount` becomes `cart-count`, but not `basket-count`.
- The step has a `--near`, a `--nth` or a `${variable}`, which the suggestion would drop.

The element may be missing because the page is broken. Look at the page first, then take the suggestion with `--use` if it is right.

`fix` changes only how the step names its element. When something else covers the button, such as a cookie banner, it puts a step in front that closes it.

### When an id was renamed

For a step with `--selector "#go"` or `--testid go`, bitti looks at the ids that the page has now. The new one can be another word altogether. Then nothing is close, and the list starts with ids that your tests don't use yet:

```text
      nearest on the page:
        1. button "Send"   --selector #submit   0.00
        2. link "Home"     --selector #home     0.00
      fix: none is close; look at the page, then bitti fix tests/order.bt:3 --use <n>
```

A check that something is gone doesn't fail after a rename, so `fix` never sees it. [Check first that it is there](../concepts/waiting.md#checks-that-something-is-gone).

## Look at every step

`--trace on-failure` keeps the page as it was after each step, with its console messages and requests. `bitti trace` shows them:

<!-- run: sed -i 's/text is 1/text is 2/' tests/cart.bt -->
<!-- run: bitti run tests --trace on-failure --timeout-ms 500 -->
```console
$ bitti trace
FAIL tests/cart.bt:3  "A product goes into the cart"  (1061 ms)
    4  ok         35 ms  goto /shop
                    at http://localhost:3000/shop, title "Shop — Acme Supply"
                    net #1 GET 200 Document /shop 8.1 KB 2 ms
                    …
    5  ok         13 ms  click --role button --name "Accept all"
    6  ok        218 ms  click --text "Add to cart"
                    …
    7  FAIL      503 ms  expect --selector "#cart-count" text is 2
                    expected --selector #cart-count text is "2" within 500 ms; saw "1"
```

`bitti trace 7` shows the step on line 7 in full, with the page as it was then. A report made with `--html report.html` has the same steps with their pictures.

## Watch it happen

```sh
bitti run tests/cart.bt --headed --slowmo 500
```

This shows the browser and waits half a second before each step that acts on the page.

To look around yourself, stop at the failure:

```sh
bitti run tests/cart.bt --pause-on-failure
```

bitti leaves the page as the failure left it, and prints a command that lets you use that very tab from a second terminal. Press Enter to go on. A `pause` step does the same at a place you choose.

## While you write

- `print` shows a value in the run's output: `print get text --selector "#subtotal"`, or `print ax` for the page's outline.
- `bitti run tests --watch` runs a file again each time you save it.
- `bitti run tests --last-failed` runs only what failed the last time.
- `bitti lint tests` finds misspelled steps and unknown variables in a moment, without a browser.
