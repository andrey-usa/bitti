# Run Gherkin files

`.feature` files run as they are, beside your other tests. There is no code to write or generate.

<!-- run -->
```gherkin
# tests/shop.feature
Feature: Shopping

  Background:
    Given I open "/practice/"

  Scenario: A lamp goes into the cart
    When I click "Add to cart: Desk lamp"
    Then I see "In your cart: 1 item"

  Scenario Outline: Ordering with <delivery> delivery
    When I click "Add to cart: Blue mug"
    And I select "<delivery>" from "Delivery"
    And I order as "Ada"
    Then I see "Thank you, Ada"

    Examples:
      | delivery |
      | Standard |
      | Express  |
```

```bt
# tests/steps.bt
step "I order as {name}"
  fill --label Name ${name}
  click --text "Place order"
```

```console
$ bitti run tests --base-url https://navigera.dev
PASS  tests/shop.feature:6  A lamp goes into the cart  (109 ms)
PASS  tests/shop.feature:10  Ordering with Standard delivery  (166 ms)
PASS  tests/shop.feature:10  Ordering with Express delivery  (160 ms)
3 passed, 0 failed in 604 ms
```

Most of these sentences are built in. "I order as" is one of our own.

## Sentences that are built in

| You write | What happens |
|---|---|
| `I open "/cart"`, or `go to`, `visit`, `navigate to`, `am on` | Opens the address |
| `I click "Apply"`, or `click on` | Clicks what shows this text |
| `I fill "Email" with "ada@example.com"`, or `fill in`, `enter` | Fills the field with this label |
| `I type "lamp" into "Search"` | The same, the other way round |
| `I select "Express" from "Delivery"`, or `in` | Chooses from a list |
| `I check "Terms"`, `I uncheck "Terms"` | Ticks a box, or takes the tick away |
| `I press "Enter"` | Presses a key |
| `I wait for "Saved"` | Waits for the text |
| `I see "Saved"`, or `should see` | The text is there |
| `I don't see "Error"`, or `shouldn't see`, `do not see` | The text isn't there |
| `the URL contains "/cart"`, or `is`, `starts with`, `ends with`, `matches` | Checks the address |
| `the title is "Your cart"`, with the same words | Checks the title |

`Given`, `When`, `Then`, `And`, `But` and `*` all mean the same to bitti.

## Your own sentences

A `step` block in any `.bt` file of the run says what a sentence does, as in the example. `{name}` stands for one word or a text in quotes, and is `${name}` in the steps under it. The steps are the usual ones, so everything in [Steps](../reference/steps.md) works.

If two blocks fit one sentence, that's an error. If nothing fits, bitti says so before the run, and how to write the block.

## What it understands

`Feature`, `Rule`, `Background`, `Scenario`, `Scenario Outline` with `Examples`, and tags. `--tag "@smoke and not @slow"` picks by tag. The keywords are English only, and tables or long texts under a step aren't supported yet.

For a tool that reads Cucumber's results, write them with `--cucumber results.json`. All [other reports](../reference/reports.md) work too.
