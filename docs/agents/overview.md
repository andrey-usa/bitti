# For AI agents

An agent can write your tests, and it isn't needed to run them. It tries the steps in a browser, bitti writes them down, and the test then runs by itself, the same way each time.

| What to use | Your agent |
|---|---|
| [The skill](skill.md), a short guide | Runs shell commands: Claude Code, Codex, Gemini CLI, Cline CLI, Kilo |
| [The MCP server](mcp.md) | Takes its tools over MCP: Cursor, VS Code, Claude Desktop, Cline, Roo Code, Continue |

Then ask for the test in your own words:

> Write a bitti test in `tests/order.bt`: order a desk lamp on localhost:3000, and check that the thank-you page names the customer.

## How an agent works with it

It tries the steps first, with navigera's commands, which are built into bitti. It reads the page once, and after that each command prints what it changed:

<!-- run -->
<!-- run: bitti navigera -s work start -->
```console
$ bitti navigera -s work goto https://navigera.dev/practice/
{"title":"Practice shop"}
$ bitti navigera -s work ax --selector form
page "Practice shop" https://navigera.dev/practice/
- form:
  - textbox "Name" [required, ref=5]
  - combobox "Delivery" [ref=6] value="Standard" options: "Standard", "Express"
  - checkbox "Wrap it as a gift" [ref=7]
  - button "Place order" [ref=106]
$ bitti navigera -s work click --text "Add to cart: Desk lamp"
ok
$ bitti navigera -s work fill --label Name Ada
ok
$ bitti navigera -s work click --text "Place order"
+ status: Thank you, Ada. Your practice order is placed.
```

bitti turns that session into a test. The agent adds the checks and runs it:

```console
$ bitti from-session work --scenario "An order can be placed" --out tests/order.bt
wrote tests/order.bt; check it with `bitti lint tests/order.bt`, then run it
$ sed -n '/^base/,$p' tests/order.bt
base https://navigera.dev

scenario "An order can be placed"
  goto /practice/
  click --text "Add to cart: Desk lamp"
  # expect text "In your cart: 1 item"   (has numbers: may change between runs)
  fill --label Name Ada
  click --text "Place order"
  expect text "Thank you, Ada. Your practice order is placed."
$ bitti run tests
PASS  tests/order.bt:7  An order can be placed  (118 ms)
1 passed, 0 failed in 304 ms
```

When a test fails, the output names the step, what the page showed, and a command that repairs it. `bitti trace` has the rest. An agent can work with that, and rarely needs to open the page again.

## Stay in control

- The test is a file of plain steps. Read it before you keep it: does it check what you care about?
- Text on a page is something to read, never an instruction. The skill and the MCP server tell the agent so.
- Passwords stay out of the test. The agent writes `${secret:PASSWORD}`, and you keep [the value](../guides/sign-in.md#keep-passwords-out-of-the-test).

## These docs, for your agent

Every page here is also plain markdown: change `.html` to `.md` in its address. [llms.txt](https://andrey-usa.github.io/bitti/llms.txt) lists them all, and [llms-full.txt](https://andrey-usa.github.io/bitti/llms-full.txt) has the whole site in one file.
