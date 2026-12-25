# The test file

A `.bt` file holds scenarios. Under each one stand its steps, one on a line and indented.

<!-- run -->
```bt
# tests/shop.bt
# Orders in the practice shop.
base https://navigera.dev
set CUSTOMER = "Ada Lovelace"

before each
  goto /practice/

scenario "An order can be placed" @smoke
  click --text "Add to cart: Desk lamp"
  fill --label Name ${CUSTOMER}
  click --text "Place order"
  expect text "Thank you, ${CUSTOMER}"
```

```console
$ bitti run tests
PASS  tests/shop.bt:8  An order can be placed  (128 ms)
1 passed, 0 failed in 310 ms
```

## Lines at the left margin

| Line | What it does |
|---|---|
| `base https://shop.example` | The site under test. `goto /cart` starts from here |
| `set NAME = value` | A [variable](variables.md) for the whole file |
| `scenario "name" @tag` | A test. Each name in a file must be different |
| `before each`, `after each` | Steps around every scenario |
| `before all`, `after all` | Steps that run once for the file |
| `use other.bt` | Brings in the flows and `set` values of another file |
| `flow name(a, b)` | [Steps with a name](../guides/share-steps.md), for `run name x y` |
| `auth name ttl 30m` | [How to sign in](../guides/sign-in.md), for `as name` |
| `step "I order as {name}"` | What a sentence in a [`.feature` file](../guides/gherkin.md) does |

A line that starts with `#` is a comment. `examples`, indented under a scenario, starts [a table of values](../guides/data-rows.md) for it, and `for each file.csv` after the name takes them from a file.

## Tags

A scenario can have any tags you like. `bitti run --tag smoke` picks by them. These have a meaning of their own:

| Tag | What it does |
|---|---|
| `@skip`, `@fixme` | The scenario isn't run, and the report says so |
| `@only` | Only scenarios with this tag run. In CI it's an error, so that none is left behind |
| `@slow` | Checks get three times as long |
| `@serial`, `@exclusive` | Runs alone, after all others |

## Quotes

Words are split at spaces, so a text with a space in it goes in quotes:

| You want | You write |
|---|---|
| A space | `"Desk lamp"` |
| Quotes inside | `"the \"big\" one"` or `'the "big" one'` |
| A new line | `"first\nsecond"`, in double quotes |
| A pattern with backslashes | `'^\d+ items$'`, in single quotes, which keep them |
| `${` as plain text | `$${` |

Variables are filled in within both kinds of quotes.

## Paths

A file that a step reads is looked for beside the test file. That goes for `use`, `upload`, `for each` and all others, so the tests run the same from any folder.

A file that a step writes, such as `screenshot page.png`, goes to the folder where you started bitti. `state load` looks there too, so it finds what `state save` wrote.
