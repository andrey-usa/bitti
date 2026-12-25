# Run a program from a test

`exec` runs a program, for what a browser can't do: fill a database, start a job, read a log.

<!-- run -->
```bt
# tests/stock.bt
scenario "The warehouse knows the lamp"
  exec ./stock.sh "Desk lamp"
    expect exit 0
    expect stdout contains "in stock"
```

```sh
# tests/stock.sh
#!/bin/sh
echo "$1: 12 in stock"
```

<!-- run: chmod +x tests/stock.sh -->
```console
$ bitti run tests
PASS  tests/stock.bt:1  The warehouse knows the lamp  (6 ms)
1 passed, 0 failed in 7 ms (no browser)
```

It runs in the test file's folder. The address your test runs against is in `BITTI_BASE_URL`, so a script can use it too.

## Use what it printed

`${exec.stdout}` is the output, `${exec.stderr}` its error output and `${exec.exit}` the exit code:

```bt
  exec ./new-order.sh
  goto /orders/${exec.stdout}
```

## When it fails

A program that ends with an error fails the step, and bitti shows the last line of its error output. If your test is about that error, say which exit code you expect:

```bt
  exec ./import.sh broken.csv
    expect exit 2
    expect stderr contains "line 3"
```

A program may take 60 seconds. `--timeout-ms` before its name sets another limit.

## Pipes and variables of the shell

`exec` starts the program itself, without a shell. For a pipe or a wildcard, start one:

```bt
  exec sh -c "ls exports | wc -l"
    expect stdout is 3
```

On Windows, use `pwsh -c "…"`.

> [!WARNING]
> A test file can run any program on your machine. Read tests from others before you run them.
