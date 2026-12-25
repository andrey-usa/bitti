# Steps

Every step you can write, with an example. Steps that use the page are navigera's commands, with the same options. Its [reference](https://navigera.dev/reference/commands.html) has them in full, and a few more that work as steps too.

A step is one line, with what it does first:

<!-- run -->
```bt
# tests/order.bt
base https://navigera.dev

scenario "An order can be placed"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  fill --label Name Ada
  select --label Delivery Express
  check --label "Wrap it as a gift"
  click --text "Place order"
  expect text "Thank you, Ada"
```

```console
$ bitti run tests
PASS  tests/order.bt:3  An order can be placed  (142 ms)
1 passed, 0 failed in 311 ms
```

## Move around

| Step | What it does |
|---|---|
| `goto /cart` | Opens an address and waits until it has loaded |
| `back`, `forward`, `reload` | What the browser's buttons do |
| `tab-select 0` | Goes to a tab, counted from 0. A link that opens a new tab takes you there by itself |
| `tab-close` | Closes the current tab |

## Use the page

[How to name an element](../concepts/naming.md) explains `--text`, `--label` and the others.

| Step | What it does |
|---|---|
| `click --text "Place order"` | A click. `click "Place order"` is the same |
| `dblclick`, `hover`, `focus` | Take an element in the same way |
| `fill --label Email ada@example.com` | Puts a text in a field, in place of what was there |
| `type lamp --label Search` | Types it key by key, for a field that reacts to each one |
| `press Enter`, `press Control+a` | Presses a key |
| `select --label Delivery Express` | Chooses from a list, by the text you see or the value behind it |
| `check --label Terms`, `uncheck` | Ticks a box, or takes the tick away |
| `upload --label Photo cat.jpg` | Puts a file in a file field |
| `drag --from-text "Task 1" --to-text Done` | Drags one element to another |
| `scroll down 500` | Scrolls. Clicks do this by themselves |
| `dialog --dismiss` | Answers the page's `alert`, `confirm` and `prompt` boxes with Cancel from now on. Without it, they get OK |

## Check, and keep values

| Step | What it does |
|---|---|
| `expect text "Thank you"` | Waits until it holds, and fails if it never does. [All checks](checks.md) |
| `save total = get text --testid total` | Keeps a result as `${total}` |
| `print get text --testid total` | Shows a result while you write the test. `print "order ${id}"` shows a line |

`get` reads the `text`, `value`, `count` or an `attr` of an element. `eval "document.title"` runs JavaScript in the page.

## Steps around steps

The lines indented under these belong to them:

| Step | What it does |
|---|---|
| `if --selector "#banner" visible` | Runs its steps only when the check holds now |
| `retry --timeout-ms 20000` | Runs its steps again until all pass, a little later each time |
| `http POST /api/orders --json '{…}'` | Sends [a request](http.md). The checks under it look at the answer |
| `exec ./seed.sh` | Runs [a program](../guides/programs.md). The checks under it look at its output |

And these stand before a step, or for several:

| Step | What it does |
|---|---|
| `optional click --text "Accept all"` | The step may fail |
| `run <flow> "Desk lamp"` | Runs [a flow](../guides/share-steps.md) with its values |
| `as customer` | Starts [signed in](../guides/sign-in.md). It goes first in the scenario |

## Wait for a person

| Step | What it does |
|---|---|
| `pause` | Stops the run with the browser open, until you press Enter |
| `handoff until url contains /account` | Shows the browser and waits until [a person](../guides/sign-in.md#when-it-takes-a-person) has done their part |

## Change the browser

Put these before the `goto`. The next scenario starts without them.

| Step | What it does |
|---|---|
| `set device "iPhone 16 Pro"` | A phone's screen, touch and name |
| `set viewport 390 844` | Only the size |
| `set media dark` | Dark colours. Also `light`, `print` and `reduced-motion` |
| `set locale de-DE`, `set timezone Asia/Tokyo` | Language and time zone |
| `set geo 52.52 13.405` | A place on the map |
| `set permissions grant camera` | A permission: `grant`, `deny` or `reset` |
| `set network fast-3g`, `set cpu 4` | A slower connection, a slower processor |
| `set offline on` | No network |
| `route "*/api/*" --abort` | [Answers requests](../guides/mock.md) in the server's place |
| `clock install --time 2026-12-24` | [The page's time](../guides/clock.md) |
| `cookies set theme dark --url https://shop.example` | A cookie |
| `state load customer.json` | Cookies and storage that `state save customer.json` wrote |
| `passkey on` | Answers passkey questions, with nobody there |

## Save what you see

| Step | What it does |
|---|---|
| `screenshot page.png` | A picture of the page. `--full-page` takes all of it |
| `pdf page.pdf` | The page as it would print |

> [!NOTE]
> Numbers such as `click 12`, which navigera's `ax` shows, aren't allowed in a test. They change from run to run.
