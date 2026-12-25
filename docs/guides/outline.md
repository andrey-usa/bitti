# Check a whole part of the page

`expect ax … matches` compares the page with an outline you write: the headings, fields and buttons that should be there, in their order.

<!-- run -->
```bt
# tests/order-form.bt
base https://navigera.dev

scenario "The order form has what it needs"
  goto /practice/
  expect ax --selector form matches
    - textbox "Name"
    - combobox "Delivery" value="Standard"
    - checkbox "Wrap it as a gift"
    - button "Place order"
```

```console
$ bitti run tests
PASS  tests/order-form.bt:3  The order form has what it needs  (92 ms)
1 passed, 0 failed in 351 ms
```

The page may have more than your outline says. What you name must be there, in that order.

## Get the outline from the page

`bitti navigera` prints it, and you copy the lines that matter:

<!-- run: bitti navigera -s look start -->
```console
$ bitti navigera -s look goto https://navigera.dev/practice/
{"title":"Practice shop"}
$ bitti navigera -s look ax --selector form
page "Practice shop" https://navigera.dev/practice/
- form:
  - textbox "Name" [required, ref=4]
  - combobox "Delivery" [ref=5] value="Standard" options: "Standard", "Express"
  - checkbox "Wrap it as a gift" [ref=6]
  - button "Place order" [ref=106]
```

Leave out each `[ref=…]`, a number that changes from run to run. `print ax --selector form` shows the same from inside a test.

## How the lines match

- A line matches when its words are there: `- button` fits every button, and `- button "Place order"` only that one.
- Lines indented under another must be inside it.
- For text that changes, write a pattern between slashes: `- heading /Order \d+/`.
- Without a target, `expect ax matches` looks at the whole page.

## When it doesn't match

The failure names the first line that has no place, and the nearest one on the page:

```bt
# tests/order-form.bt
base https://navigera.dev

scenario "The order form has what it needs"
  goto /practice/
  expect ax --selector form matches
    - textbox "Name"
    - combobox "Delivery" value="Express"
```

```console
$ bitti run tests --timeout-ms 500
FAIL  tests/order-form.bt:3  The order form has what it needs  (601 ms)
      line 5: expect ax --selector form matches
      expected ax --selector form to match the tree under it within 500 ms: no line matches `- combobox "Delivery" value="Express"`; nearest: `- combobox "Delivery" value="Standard" options: "Standard (selected)", "Express"`
      at https://navigera.dev/practice/, title "Practice shop"
      screenshot .bitti/runs/1798176736/order-form-the-order-form-has-what-it-needs/screenshot.png
0 passed, 1 failed in 796 ms
```
