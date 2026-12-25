# Share steps between tests

Give steps a name with `flow`, and run them by that name wherever you need them. Put the flows in a file of their own, and any test can use them:

<!-- run -->
```bt
# tests/flows/shop.bt
flow open-shop()
  goto /shop
  optional click --text "Accept all" --timeout-ms 500

flow add(product)
  fill --label "Search products" ${product}
  press Enter
  click --role button --name "Add ${product} to cart"
```

```bt
# tests/cart.bt
use flows/shop.bt
base http://localhost:3000

before each
  run open-shop

scenario "Two products go into the cart"
  run add "Titanium Bolt"
  run add "Copper Spring"
  expect --selector "#cart-count" text is 2

scenario "The cart page lists what was added"
  run add "Titanium Bolt"
  goto /cart
  expect text "Titanium Bolt"
```

```console
$ bitti run tests
PASS  tests/cart.bt:12  The cart page lists what was added  (562 ms)
PASS  tests/cart.bt:7  Two products go into the cart  (901 ms)
2 passed, 0 failed in 1.4 s
```

`run add "Titanium Bolt"` runs the steps of `add`, with `${product}` filled in. `use` takes the flows and the `set` values of another file. Its path starts from the file it stands in.

When a step in a flow fails, bitti names the line in the flow and the line that ran it.

## Do something before every scenario

| Block | When it runs |
|---|---|
| `before each` | Before every scenario in the file |
| `after each` | After every scenario, also when it failed |
| `before all` | Once, before the first scenario. Every scenario sees what it saves |
| `after all` | Once, after the last one |

Every scenario starts with a clean browser, so there is nothing to undo there. Use `after each` for what your test left on the server.

If `before all` fails, none of the file's scenarios run.

## Steps that don't always apply

A cookie banner may show or not. `optional` before a step lets it fail:

```bt
  optional click --text "Accept all" --timeout-ms 500
```

For more than one step, ask first with `if`. It takes the same checks as `expect`:

```bt
  if --selector "#cookie-settings" visible
    uncheck --label Advertising
    click --text "Save my choice"
```

> [!TIP]
> To skip the sign-in form in every test, use [an `auth` block](sign-in.md). It signs in once for the whole run.
