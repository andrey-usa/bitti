# How a run works

bitti reads your test files, starts Chrome, and plays the scenarios in it, several at once.

1. bitti reads all the files. A misspelled step or a missing flow stops the run here, before a browser starts. `bitti lint` does only this part, and also warns about variables that nothing sets.
2. It starts one browser, hidden unless you ask for `--headed`. If no scenario needs a page, there is no browser at all.
3. It runs several scenarios at once: half as many as your computer has processors, and at most 8. `--workers` changes that.
4. It prints each result as the scenario ends, and writes the reports you asked for.

## Every scenario starts clean

A scenario has cookies, storage, tabs and settings of its own. Nothing another scenario did in the browser can reach it, so the order doesn't matter.

What a test does on your server is another matter: that stays, and other tests see it. Give each test data of its own. `${run.id}` is a text that is new in each run:

```bt
scenario "A new customer can sign up"
  goto /register
  fill --label Email ada+${run.id}@example.com
```

When two tests must not run at the same time, tag them `@serial`. Such a scenario runs alone, after the others.

## What's inside

bitti is one program. It has [navigera](https://navigera.dev) built in, which drives the browser: each step in a test is one of its commands. There's no driver, no Node, and nothing to keep in step with your Chrome version.

A click is a real click. bitti moves the mouse to the middle of the element and presses it, so the page gets the same events as from your hand. If something covers the button, the step fails, as it would for a person.

No AI model takes part in a run. A model may help you [write a test](../agents/overview.md), but the finished test does the same thing every time. bitti sends no data about you or your tests to anyone.

## Where it keeps things

| Folder | What's in it |
|---|---|
| `.bitti/runs/<time>/` | Screenshots, traces and downloads of that run |
| `.bitti/auth/` | Cookies of the users that [`auth`](../guides/sign-in.md) signed in |
| `.bitti/last-run.json` | What failed the last time, for `--last-failed` and `bitti fix` |
| `.bitti/timings.json` | How long each scenario took. The slowest start first |

You can delete `.bitti` at any time. Add it to your `.gitignore`.
