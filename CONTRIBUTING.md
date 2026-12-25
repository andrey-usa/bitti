# Contributing

Bug reports and pull requests are welcome. For anything larger than a fix, open an issue first, so we can agree on the approach before you write the code.

## Build and test

You need Rust, Python 3 and a Chrome or Chromium. bitti uses [navigera](https://github.com/andrey-usa/navigera) as a library, from the folder beside it:

```sh
git clone https://github.com/andrey-usa/navigera --branch next
git clone https://github.com/andrey-usa/bitti
cd bitti
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The tests drive a real browser. Without one they are skipped, except in CI. The test for comparing downloads also needs `pip install compara`, and is skipped without it.

## Try your change by hand

navigera's demo shop is a good place for it:

```sh
python3 ../navigera/bench/site/server.py --port 8000 &
target/debug/bitti run examples/bench-site --base-url http://127.0.0.1:8000
```

If you change how steps wait or click, run [the 40 scenarios on difficult pages](bench/suite40/README.md) too.

## Change the docs

Every page of [the website](https://andrey-usa.github.io/bitti/) comes from a file in this repository: `docs/`, the README, the changelog. `docs-site/site.toml` says which page is made from what. When you add or change an option, change its page in `docs/reference/` and the skill in `skills/bitti/` too.

```sh
# Run the examples on a page, and compare what they print
python3 docs-site/examples.py --binary target/debug/bitti docs/guides/mock.md
# Check that every command, option, step and check is in the reference
python3 docs-site/examples.py --binary target/debug/bitti --reference
# Build the site, and check its links and how it reads
python3 docs-site/build.py --binary target/debug/bitti --write --mdbook mdbook
```

In a page, write `?` under a command, and `examples.py --write` puts in what the command prints. The start of `examples.py` says what else a page can hold.

The docs link to no commercial service, not even as an example. Say what works with any of them.

## What runs in CI

| Workflow | When | What it does |
|---|---|---|
| `ci.yml` | Every change | Tests on Linux, macOS and Windows, with the 40 scenarios. It also tries the GitHub Action, the container image and Electron apps |
| `docs.yml` | Every change | Builds the website and checks it |
| `gate.yml` | Every change | Counts how much work it is to read a big test suite. It may be 5% more than in the last release |
| `fuzz.yml` | Every night, and when the code changes | Feeds broken input to the parts that read files |
| `bench.yml` | Every Tuesday | [The benchmark against Playwright Test](bench/todomvc/README.md) |
| `repeat.yml` | By hand | Runs one test many times, to catch one that fails now and then |

CI builds bitti's `next` with navigera's `next`. A release uses the version of navigera that it names.
