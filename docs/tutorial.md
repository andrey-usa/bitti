# Your first test

Write a test that puts a lamp in a cart and orders it. Then watch it fail, and let bitti repair it. It takes about five minutes, and you need only [bitti](install.md) and Chrome.

You'll test a [practice shop](https://navigera.dev/practice/) made for this page. Nothing there is for sale, and nothing you type leaves your browser.

## 1. Write the test

Make a folder called `tests`, and put this file in it:

<!-- run -->
```bt
# tests/shop.bt
base https://navigera.dev

scenario "A lamp goes into the cart"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  expect text "In your cart: 1 item"
```

`base` is the address of the site. A `scenario` is one test, with its steps indented under it. `expect` is a check: here, that the page shows this text.

## 2. Run it

```console
$ bitti run tests
PASS  tests/shop.bt:3  A lamp goes into the cart  (125 ms)
1 passed, 0 failed in 696 ms
```

bitti started Chrome without a window, ran the steps and closed it again. `tests/shop.bt:3` is where the scenario stands: line 3 of the file.

## 3. Fill in a form

Now order something. Put this second file next to the first. It names each field by its label, the way you'd tell a person:

```bt
# tests/order.bt
base https://navigera.dev

scenario "An order can be placed"
  goto /practice/
  click --text "Add to cart: Blue mug"
  fill --label Name "Ada Lovelace"
  select --label Delivery Express
  check --label "Wrap it as a gift"
  click --text "Place order"
  expect text "Thank you, Ada Lovelace"
```

`bitti run tests` runs every test file in the folder:

```console
$ bitti run tests
PASS  tests/shop.bt:3  A lamp goes into the cart  (98 ms)
PASS  tests/order.bt:3  An order can be placed  (156 ms)
2 passed, 0 failed in 462 ms
```

Each scenario starts in a clean browser, with no cookies and an empty cart. So they can run side by side, and in any order.

## 4. See it fail

Sooner or later a page changes, and the test still has the old words. Try it: in `tests/order.bt`, write `Place my order` in place of `Place order`, as if the shop had once called its button that. Then run it again:

<!-- run: sed -i 's/Place order/Place my order/' tests/order.bt -->
```console
$ bitti run tests/order.bt
FAIL  tests/order.bt:3  An order can be placed  (5.2 s)
      line 9: click --text "Place my order"
      click text "Place my order": no element with text "Place my order" within 5000 ms (the screenshot shows the page; a locator such as --role button --name "…" or --label may find it)
      at https://navigera.dev/practice/, title "Practice shop"
      nearest on the page:
        1. button "Place order"   --role button --name "Place order"   0.87
        2. heading "Your order"   --role heading --name "Your order"   0.45
      fix: bitti fix tests/order.bt:9 --use 1
      screenshot .bitti/runs/1798176211/order-an-order-can-be-placed/screenshot.png
0 passed, 1 failed in 5.4 s
```

You see the step that failed, what bitti looked for, and what the page has that comes closest. The screenshot shows the page at that moment.

## 5. Let bitti repair it

`fix` puts a suggestion into your test. The failure showed you the command:

```console
$ bitti fix tests/order.bt:9 --use 1
tests/order.bt:9
  - click --text "Place my order"
  + click --role button --name "Place order"
$ bitti run tests/order.bt
PASS  tests/order.bt:3  An order can be placed  (148 ms)
1 passed, 0 failed in 329 ms
```

Read the change before you keep it. bitti knows what is on the page, and only you know what should be there.

## Where to go next

- [Record a test](guides/record.md): click through your site, and bitti writes the steps.
- [Sign in once](guides/sign-in.md) for all your tests.
- [Name an element](concepts/naming.md) so that your test still finds it next month.
- [Run your tests in CI](guides/ci.md) on every push.
- `bitti run --help` lists every option, and [Checks](reference/checks.md) lists everything `expect` can check.
