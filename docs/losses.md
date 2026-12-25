# Where Playwright does better

In our benchmark, nowhere: in [run 51114108724](https://github.com/andrey-usa/bitti/actions/runs/51114108724) of 2026-12-22, bitti was ahead in time, processor time and memory. If Playwright Test had been more than 2% better in one of them, this page would list it.

But that benchmark runs tests that both tools can run. Playwright also does things that bitti doesn't.

## Choose Playwright if you need

| What | Playwright | bitti |
|---|---|---|
| More browsers | Chromium, Firefox and WebKit, the engine of Safari | [Chrome](concepts/browsers.md), and Lightpanda for tests that don't look at the page |
| Tests as code | TypeScript, JavaScript, Python, Java or .NET, with every library they have | Plain text. JavaScript goes in an `eval` step, any other program in [`exec`](guides/programs.md) |
| Tests in your editor | An extension for VS Code | None. Tests are text files, and you run them in a terminal |
| A page to look into a trace | Its Trace Viewer | [`bitti trace`](guides/fix-a-test.md) in the terminal, and an HTML report |

[Playwright's own description](https://github.com/microsoft/playwright#readme) has the full list.
