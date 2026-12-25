# The `http` step

`http` sends a request of your own, beside the page. The checks for it stand under it.

```bt
  http POST /api/users --json '{"email": "ada@example.com"}'
    expect status 201
  save id = json $.id
```

An address without a host starts from `base`. Any method works.

## What to send

| Option | What it sends |
|---|---|
| `--json '{"qty": 2}'`, `--json-file order.json` | JSON |
| `--body "plain text"`, `--body-file note.txt` | Any text |
| `--form user=ada --form qty=2` | A form, as a browser sends one |
| `--multipart name=Ada --multipart photo=@cat.jpg` | A form with files. `@` takes the file beside the test, and `;type=image/jpeg` after it sets its type |
| `--query page=2` | A value in the address, encoded for you |
| `--header "X-Trace: 1"` | A header |
| `--user ada:${secret:PASSWORD}` | A name and password (Basic) |
| `--bearer ${secret:TOKEN}` | A token |

A request has one kind of body. `--query`, `--header`, `--form` and `--multipart` can be there several times.

## How to send it

| Option | What it does |
|---|---|
| `--no-follow` | Shows a redirect itself instead of where it leads |
| `--insecure` | Accepts a certificate that nobody has signed, as on a local server |
| `--timeout-ms 20000` | Waits longer for the answer |

## What comes back

An answer of 400 or more fails the step, unless `expect status` stands under it. The [checks](checks.md#requests-you-send) can look at every part of an answer, and `save` keeps one:

```bt
  save id = json $.id
  save next = header Location
```

`print http` shows the last answer in full. `print body`, `print json $.items` and `print header Location` show a part.

Cookies are shared with the page. A sign-in with `http` signs the page in, and a page that is signed in sends its cookies with `http` too.

## GraphQL

```bt
  http POST /graphql --graphql "query($id: ID!) { product(id: $id) { name } }" --variables '{"id": "p1"}'
    expect json $.data.product.name is "Trail shoe"
```

`--graphql-file` takes the query from a file, and `--operation` names one in it. An answer with `errors` fails the step, even when its status is 200, unless a check under it looks at `json $.errors`.

## What a schema can say

`expect json $ schema` reads JSON Schema in the drafts 4 to 2020-12, and OpenAPI 3 files in JSON.

It checks types, required and extra fields, lists, lengths, limits, patterns, `enum`, `const`, `allOf`, `anyOf`, `oneOf`, `not`, `if` and `$ref` within the file. Of `format` it knows `date-time`, `date`, `time`, `email`, `uuid`, `uri`, `ipv4` and `ipv6`. It passes over words it doesn't know.
