# How to name an element

Name a button or a field as a person would: by what it says.

```bt
  click --text "Place order"
  fill --label Email ada@example.com
  click --role button --name "Remove the lamp"
```

| Name it by | Best for |
|---|---|
| `--text "Place order"` | Buttons and links, by what they say |
| `--label Email` | Fields, by the label beside them |
| `--role button --name "Remove"` | Icons, and anything whose name isn't on the page as text |
| `--placeholder "Search…"` | A field that only has a hint in it |
| `--testid total` | An element with a `data-testid`, which stays when the words change |
| `--selector "#total"` | CSS, when nothing else fits |

Start at the top. Names that people see also tell you when a change broke something for them.

## When several fit

`--near` takes the one in the same row or card as a text:

```bt
  click --role button --name Remove --near "Desk lamp"
```

`--nth 0` takes the first, `--nth 1` the second. The order can change with the page, so prefer `--near`.

`--within` makes `expect text` look inside one element only:

```bt
  expect text "1 item" --within --role dialog --name Cart
```

## Find the right name

Ask bitti what the page has. It prints each element with its role and its name:

<!-- run -->
<!-- run: bitti navigera -s look start -->
```console
$ bitti navigera -s look goto https://navigera.dev/practice/
{"title":"Practice shop"}
$ bitti navigera -s look ax --selector form
page "Practice shop" https://navigera.dev/practice/
- form:
  - textbox "Name" [required, ref=6]
  - combobox "Delivery" [ref=7] value="Standard" options: "Standard", "Express"
  - checkbox "Wrap it as a gift" [ref=8]
  - button "Place order" [ref=107]
```

`textbox "Name"` becomes `--label Name`, or `--role textbox --name Name`.

If a name in your test is wrong, the failure shows the closest ones, and [`bitti fix`](../guides/fix-a-test.md) puts one in.

## What you don't need to care about

- **Frames.** bitti looks inside them too. `--frame` narrows it down to one.
- **Web components.** Elements in a shadow root are found like all others.
- **The place on the page.** bitti scrolls to the element first.

> [!NOTE]
> The numbers in `[ref=12]` are for trying things out by hand. A test can't use them, because they change from run to run.
