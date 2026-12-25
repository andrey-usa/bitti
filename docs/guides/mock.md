# Answer in the server's place

What does your page show when a list is empty, or when the server is down? `route` answers a request itself, so you can test that without touching the server.

<!-- run -->
```bt
# tests/shop.bt
base http://localhost:3000

scenario "An empty shop says so"
  route "*/api/products*" --status 200 --body '{"items": [], "total": 0, "more": false}'
  goto /shop
  expect text "No products match."
```

```console
$ bitti run tests/shop.bt
PASS  tests/shop.bt:3  An empty shop says so  (423 ms)
1 passed, 0 failed in 736 ms
```

Put the `route` before the `goto`: it holds for requests from then on. `*` stands for any text in the address. The next scenario starts without it.

A longer answer can come from a file beside the test: `--body-file products.json`.

## Test an error

Answer with another status, or cut the request off:

```bt
  route "*/api/orders" --status 503 --body '{"error": "try again later"}'
  route "*/api/orders" --abort
```

`route "*.woff2" --abort` keeps something from loading at all.

## Change a part of the real answer

With `--modify` the request goes to the server, and the test changes what comes back:

```bt
# tests/changed.bt
base http://localhost:3000

scenario "A long name doesn't break the list"
  route "*/api/products*" --modify --replace "Nickel Hinge" "Nickel Hinge, polished, with a very long name"
  goto /shop
  expect text "Nickel Hinge, polished, with a very long name"
```

<!-- passes: bitti run tests/changed.bt -->

`--set-header "Name: value"` changes a header.

## Play back a recording

bitti can answer a whole site from a HAR file, the format in which browsers save their network traffic:

```bt
  route --har shop.har
  goto http://localhost:3000/shop
```

To make one, open the site with the [browser commands](record.md#from-a-session-in-the-terminal) and save its requests:

<!-- run: bitti navigera -s shop start -->
```console
$ bitti navigera -s shop goto http://localhost:3000/shop
{"title":"Shop — Acme Supply"}
$ bitti navigera -s shop network --har shop.har
{"entries":3,"har":"/home/you/project/shop.har"}
```

A request that isn't in the file fails. `--not-found continue` lets it through to the network.

## Check what the page sent

`expect request` looks at the requests the page made:

```bt
  click --text "Add to cart"
  expect request POST /api/cart status 200
  expect no request GET */api/ads*
```

It can also read the answer: see [requests in the checks](../reference/checks.md#requests-the-page-made).
