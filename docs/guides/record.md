# Record a test

Use your site by hand, and bitti writes down each thing you do as a step.

```sh
bitti record http://localhost:8000/form --out tests/order.bt
```

A browser opens. Click, fill in and choose as a visitor would, then close it. Your test is in the file:

<!-- run -->
<!-- run: mkdir tests; bitti record 'http://localhost:8000/form?auto=1' --out tests/order.bt --headless --for 3; sed -i 's/?auto=1//' tests/order.bt -->
```console
$ cat tests/order.bt
# Recorded with bitti.
# Read it through, keep the checks that matter, and add an `expect` for what
# the test is about.

base http://localhost:8000

scenario "Recorded"
  goto /form
  fill --role textbox --name Email ada@example.com
  check --role checkbox --name "Gift wrap"
  click --selector "#tip >>> button"
  select --role combobox --name Size Large
  click --role link --name "Place order"
  expect url ends-with /done
```

bitti picks a name for each element that should last: a test id, a role and name, a label, a placeholder or its text. It falls back to CSS only when none of these finds the element.

## What becomes a step

| You | The test gets |
|---|---|
| Click, tick a box, choose from a list, upload a file, press Enter | One step for each |
| Type in a field | One `fill` with the last value, however often you typed |
| Go to another page | An `expect url` check |
| Type a password | `${secret:PASSWORD}` in place of what you typed, which is never saved |

The file is written after every step, so you can also stop with Ctrl-C.

## Add the checks

A recording knows what you did, and not what you were looking for. Read it through, then add an `expect` for what the test is about:

```bt
  expect text "Thanks"
  expect no errors
```

[Checks](../reference/checks.md) lists everything you can expect.

## Go on from a test you have

`--extend` runs a scenario to its end, then hands you the browser. What you do next goes in after its last step:

```sh
bitti record --extend tests/order.bt --scenario "An order can be placed"
```

Without `--scenario` it takes the last one in the file. The scenario has to pass first.

## From a session in the terminal

You or [an AI agent](../agents/overview.md) can also try things out with navigera's commands, which are built into bitti. `from-session` then turns that session into a test:

<!-- run: bitti navigera -s work start -->
```console
$ bitti navigera -s work goto https://navigera.dev/practice/
{"title":"Practice shop"}
$ bitti navigera -s work click --text "Add to cart: Desk lamp"
ok
$ bitti from-session work --scenario "A lamp goes into the cart" --out tests/lamp.bt
wrote tests/lamp.bt; check it with `bitti lint tests/lamp.bt`, then run it
$ cat tests/lamp.bt
# Written by bitti from the navigera session work.
# Read it through, keep the checks that matter, and add an `expect` for what
# the test is about.

base https://navigera.dev

scenario "A lamp goes into the cart"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  # expect text "In your cart: 1 item"   (has numbers: may change between runs)
```

Reading the page isn't a step, so you can look around as much as you like. Something bitti can't repeat, such as a click at a point on the screen, is left as a `# left out:` line.

> [!NOTE]
> Recording needs a screen. On a server, `--headless --for 30` records for 30 seconds without one, for a page that a script is using.
