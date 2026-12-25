# Tests on difficult pages

A failed test should mean that something is broken, and not that a page was slow today. So 40 scenarios run for every change to bitti, in a shop and on pages that were built to be difficult.

Each runs three times, in random order, on three systems. None gets a second try, so one bad moment would show. This is [the run of 2026-12-24](https://github.com/andrey-usa/bitti/actions/runs/51610661445):

| System | Passed | Time |
|---|---:|---:|
| Linux | 120 of 120 | 27.6 s |
| Windows | 120 of 120 | 30.8 s |
| macOS | 120 of 120 | 44.3 s |

## What makes a page difficult

Real pages do all of this. Here it happens every time:

- A picture never finishes loading.
- The content shows up seconds after the page.
- The button is replaced by a new one every 1.5 seconds.
- The button slides in from the side.
- A message covers the button for 2 seconds.
- The button is there, and does nothing for its first 1.5 seconds.
- The server takes seconds to answer.
- A list loads more only when you scroll to its end.
- The address changes three times before the page is there.
- A form sits in a frame inside a frame, or comes from another site.
- A button is hidden inside a web component, and has no name.

The other 25 scenarios are everyday ones in the shop: search, sort, a cart, a coupon, signing in, a form with a file, a whole order.

## Run it yourself

With bitti installed, from the folder `bench/suite40` of the repository:

```sh
python3 site/server.py --port 18001 &
python3 gauntlet/server.py --port 18201 --xo-port 18202 --seed 7 --jitter 0 --telemetry 1 &
GAUNTLET_URL=http://127.0.0.1:18201 bitti run bt --base-url http://127.0.0.1:18001 --workers 4 --repeat 3 --shuffle
```

The same 40 tests for Playwright Test are in `pw/`, if you want to compare how they are written.
