# Test an API

`http` sends a request, and the checks under it look at the answer. A test made only of requests starts no browser, so it takes milliseconds.

<!-- run -->
```bt
# tests/users.bt
base http://localhost:8000

scenario "A new user can be created" @api
  http POST /api/users --json '{"email": "ada@example.com", "role": "shopper"}'
    expect status 201
    expect json $.role is shopper
    expect time < 500ms
```

```console
$ bitti run tests/users.bt
PASS  tests/users.bt:3  A new user can be created  (7 ms)
1 passed, 0 failed in 8 ms (no browser)
```

Requests and pages mix. A test can create an order through the API and then look at it in the browser, or the other way round. They share their cookies.

## Look at the answer

| Check | What it looks at |
|---|---|
| `expect status 201` | The status |
| `expect json $.items[0].sku is sku-1` | One value in the JSON |
| `expect json $.items count >= 1` | How many items a list has |
| `expect json $ contains '{"role": "shopper"}'` | The parts you name. The rest may be anything |
| `expect header Location ends-with /u/1` | A header |
| `expect body contains "shopper"` | The whole answer as text |
| `expect time < 500ms` | How long it took |

An answer of 400 or more fails the step by itself. When that's what you test, put `expect status 404` under it.

## Use a value in the next request

`save` keeps a value, and `${id}` puts it in a later step:

```bt
# tests/order.bt
base http://localhost:8000

auth ada
  http POST /api/login --form user=ada --form password=${secret:API_PASSWORD}

scenario "An order has a number" @api
  as ada
  http POST /api/order --json '{"sku": "sku-1", "qty": 2}'
  save order = json $.id
  print "order ${order}"
  http GET /api/profile
    expect json $.address.city is Oslo
```

<!-- run: export API_PASSWORD=hunter22 -->
```console
$ bitti run tests/order.bt
PASS  tests/order.bt:6  An order has a number  (11 ms)
  print, line 10:
    order ORD-7
1 passed, 0 failed in 12 ms (no browser)
```

`auth` [signs in once](sign-in.md) for all scenarios that start with `as ada`. `print http` shows the whole last answer while you write a test.

## Wait for something in the background

`retry` runs the steps under it again until they pass:

```bt
# tests/job.bt
base http://localhost:8000

scenario "The export finishes" @api
  http POST /api/jobs
  save job = json $.id
  retry --timeout-ms 20000
    http GET /api/jobs/${job}
      expect json $.status is done
```

<!-- passes: bitti run tests/job.bt -->

## Check the shape of an answer

With a JSON Schema you check every field at once:

```bt
# tests/items.bt
base http://localhost:8000

scenario "Every item has a price" @api
  http GET /api/items
    expect json $ schema items.schema.json
```

<!-- file: tests/items.schema.json -->
```json
{
  "type": "array",
  "items": {
    "required": ["sku", "price"],
    "properties": { "sku": { "type": "string" }, "price": { "type": "number" } }
  }
}
```

```console
$ bitti run tests/items.bt
FAIL  tests/items.bt:3  Every item has a price  (4 ms)
      line 4: http GET /api/items
      under the `http`, line 5 `expect json $ schema items.schema.json`: expected json $ to match schema items.schema.json; it doesn't: $[1].price: expected number, got string "5"
      last http: GET http://localhost:8000/api/items -> 200 (4 ms, 57 B, application/json)
        [{"sku": "a", "price": 9.99}, {"sku": "b", "price": "5"}]
0 passed, 1 failed in 5 ms (no browser)
```

The failure says which value doesn't fit, and shows the answer. An OpenAPI 3 file works too, if it's JSON: `schema openapi.json#/components/schemas/Item`.

To compare with a whole answer you saved before, use [`expect json $ snapshot`](../reference/checks.md#requests-you-send).

[`http` in the reference](../reference/http.md) has forms, file uploads, headers, tokens and GraphQL.
