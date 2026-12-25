# Security

Report a vulnerability privately, through [GitHub security advisories](https://github.com/andrey-usa/bitti/security/advisories/new), and not in a public issue. You'll get an answer within a few days. Fixes go into the latest release.

## A test is a program

A test can start programs, send requests, and read and write files. Look at a test from someone else before you run it, as you would with a script.

## What protects you

- What a page shows is text to check, never an instruction.
- `${secret:NAME}` keeps a password out of the test. Its value is `***` in everything that bitti prints or saves.
- The cookies of [a saved sign-in](docs/guides/sign-in.md) are in `.bitti/auth/`, in files that only you can read.
- [Over MCP](docs/agents/mcp.md#what-it-may-touch), an agent can only use files in the folder where the server runs, and can't choose which browser program is started.

## What to look out for

- Reports, traces and screenshots show your pages, with everything that was on them. Look at them before you share them.
- Keep `.bitti` and your file with secrets out of git.
- In [a container](docs/guides/container.md), Chrome runs without its own sandbox. The container is then what keeps a page in.

## What to report

- A secret shows up in something that bitti prints or saves.
- A page makes bitti read or write a file, start a program, or send something the test didn't ask for.
- `bitti mcp` does more than its tools say.
- The GitHub Action, a release or the container image runs something it shouldn't.
