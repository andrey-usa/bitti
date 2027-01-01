# Checks

A check is a step that starts with `expect`. It waits until it holds, up to 5 seconds, and fails if it never does.

```bt
  expect text "Thank you"
  expect --testid total text is "$36.00"
  expect url ends-with /thanks
  expect no errors
```

## How values are compared

| Word | It holds when the value |
|---|---|
| `is` | is exactly this. Numbers compare as numbers, so `1` is `1.0` |
| `contains`, `starts-with`, `ends-with` | has this text in that place |
| `matches '^ORD-\d+$'` | fits the pattern |
| `>`, `>=`, `<`, `<=` | is a number that large or small |

## For any check

- `expect not …` turns it around. It also passes when there is no such element, so [check first that it is there](../concepts/waiting.md#checks-that-something-is-gone).
- `--timeout-ms 20000` gives it another limit.
- `--soft` notes a failure and goes on. The scenario fails at its end, with all of them.

## The page

| Check | What it looks at |
|---|---|
| `expect text "Saved"`, `expect no text "Error"` | A text anyone can see, anywhere on the page |
| `expect text "1 item" --within --role dialog` | The same, inside one element |
| `expect url contains /cart` | The address |
| `expect title is "Your cart"` | The title |
| `expect js "document.links.length" > 10` | Any JavaScript. Without a comparison it must come out true |
| `expect js --file totals.js` | The same, from a file beside the test, for more than a line |

## An element

| Check | What it looks at |
|---|---|
| `expect --label Email visible` | Its state: `visible`, `hidden`, `enabled`, `disabled`, `checked`, `unchecked`, `focused`, `editable` or `empty` |
| `expect --testid total text is "$36.00"` | Its text, as it shows. A line break counts as a space |
| `expect --label Email value contains @` | What is in the field |
| `expect --text Docs attr href ends-with /docs` | One of its attributes |
| `expect --testid badge style color is "rgb(0, 128, 0)"` | Its look, as the browser computed it |
| `expect --selector ".row" count >= 3` | How many there are |
| `expect ax --selector form matches` | [A whole part of the page](../guides/outline.md), as an outline |
| `expect screenshot home` | [Its picture](../guides/screenshots.md) |

## Requests the page made

| Check | What it looks at |
|---|---|
| `expect request POST */api/orders status 201` | A request like this was made. `*` stands for any text |
| `expect request POST */api/orders json $.total is 36` | A value in the answer |
| `expect request GET */api/items body contains lamp` | The answer as text |
| `expect request GET */api/items count is 1` | How many there were |
| `expect no request GET */ads/*` | None was made |

## Requests you send

These go under [an `http` step](http.md):

| Check | What it looks at |
|---|---|
| `expect status 201` | The status |
| `expect json $.id matches '^u-'` | A value in the JSON |
| `expect json $.items count is 2` | How many items a list has |
| `expect json $ contains '{"role": "admin"}'` | The parts you name. The rest may be anything |
| `expect json $ schema user.schema.json` | The whole shape, against a JSON Schema |
| `expect json $ snapshot user --ignore $.id` | The whole answer, against the one you approved |
| `expect header Content-Type contains json` | A header |
| `expect body contains shopper` | The answer as text |
| `expect time < 300ms` | How long it took |

A path starts with `$`: `$.items[0].name`, or `$["odd key"]`.

A `snapshot` works like [a screenshot](../guides/screenshots.md): the first run writes the file and fails, so that you look at it. `--update-snapshots` writes it again. The file is `<test file>.snapshots/user.json`, beside the test.

## Cookies, storage and downloads

| Check | What it looks at |
|---|---|
| `expect cookie sid`, `expect no cookie sid` | Whether a cookie is there |
| `expect cookie theme is dark` | Its value |
| `expect storage local cart contains lamp` | A value in the page's `local` or `session` storage. `absent` after the key: there is none |
| `expect download "report-*.csv"` | [A file has arrived](../guides/files.md) |
| `expect no download "*.exe"` | None has |

## Mistakes, access and speed

| Check | What it looks at |
|---|---|
| `expect no errors` | No JavaScript error, and nothing red in the console |
| `expect console contains ready` | A message in the console |
| `expect no console "deprecated"` | No such message |
| `expect accessible` | [The rules of accessibility](../guides/accessibility.md): the sets `wcag2a`, `wcag2aa`, `wcag21a` and `wcag21aa` |
| `expect lcp < 2.5s` | [Speed](../guides/speed.md): `lcp`, `fcp`, `ttfb`, `load`, `inp` or `cls` |

## Programs and variables

| Check | What it looks at |
|---|---|
| `expect exit 0` | The exit code of the last [`exec`](../guides/programs.md) |
| `expect stdout contains done`, `expect stderr is ""` | What it printed |
| `expect ${total} > 0` | A value you kept with `save` |
