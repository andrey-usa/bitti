# Run a scenario for many values

Put the values in a table under `examples`. The scenario runs once for each row:

<!-- run -->
```bt
# tests/search.bt
base http://localhost:3000

scenario "A search for ${word} finds ${product}"
  goto /shop
  fill --label "Search products" ${word}
  press Enter
  expect text ${product}

  examples
    | word     | product       |
    | titanium | Titanium Bolt |
    | copper   | Copper Spring |
    | hinge    | Nickel Hinge  |
```

```console
$ bitti run tests
PASS  tests/search.bt:3  A search for titanium finds Titanium Bolt  (482 ms)
PASS  tests/search.bt:3  A search for copper finds Copper Spring  (502 ms)
PASS  tests/search.bt:3  A search for hinge finds Nickel Hinge  (496 ms)
3 passed, 0 failed in 1.6 s
```

The first row names the columns, and each column is a variable in the steps and in the scenario's name. The rows run at the same time as other scenarios, each in a clean browser.

## Take the rows from a file

A longer list is easier to keep as CSV:

```csv
# tests/wrong-logins.csv
email,password
demo@acme.test,hunter3
nobody@acme.test,hunter2
```

```bt
# tests/login.bt
base http://localhost:3000

scenario "${email} can't sign in with ${password}" for each wrong-logins.csv
  goto /login
  fill --label Email ${email}
  fill --label Password ${password}
  click --role button --name "Sign in"
  expect text "Wrong email or password."
```

The path starts from the test file. The first line names the columns.

## Run only some of them

`--grep` picks scenarios by a part of their name:

```console
$ bitti run tests --grep "can't sign in"
PASS  tests/login.bt:3  nobody@acme.test can't sign in with hunter2  (111 ms)
PASS  tests/login.bt:3  demo@acme.test can't sign in with hunter3  (111 ms)
2 passed, 0 failed in 362 ms
```

> [!TIP]
> For a value that must be new each time, such as an email address, use `${run.id}`: `ada+${run.id}@example.com`. [Variables](../reference/variables.md) lists the others.
