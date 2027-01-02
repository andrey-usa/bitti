# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- Built on navigera 0.23.10.

## [0.10.3] - 2027-01-02

### Changed

- Built on navigera 0.23.9.

### Fixed

- `keydown Shift` goes with the clicks, drags and keys after it until `keyup`.
  The page saw them without Shift before, so a test could not select a range.
- A step waited for a hidden element until its time was up when a visible one
  that fits as well came a moment later. It takes the visible one now. With a
  dialog open, it takes the button in it, not the same one behind it.
- A text check takes a line break, an indent or a no-break space for a space:
  `text contains "Memory 416 GiB"` holds where the page shows that on two
  lines. So does `expect text`, and `expect no text` finds such a text too. A
  pattern (`matches`) still sees the text as it is.
- A page that replaced `setTimeout` after the first step on it, as a fake clock
  does, lost its own with the next step. It keeps it now.
- With Lightpanda 1.0.12, on a page that has replaced `setTimeout` (a fake
  clock for example), each click took up to a second longer. The browser's own
  timer is in another place in that version, and bitti waited for the page's.
- A test with `--engine lightpanda` failed with "address already in use" when
  another program had the browser's port for just a moment. The browser is
  started again on another port now.

## [0.10.2] - 2026-12-31

### Changed

- Built on navigera 0.23.7.

### Fixed

- With `--engine lightpanda` and more than one worker, two workers could end
  up in one browser when both started theirs at the same moment. A test then
  failed as soon as the other worker closed that browser. Each has its own now.

## [0.10.1] - 2026-12-30

### Changed

- Built on navigera 0.23.6.

### Fixed

- A limit for `lcp` or `cls` right after `goto` passed on pages that were too
  slow. It was checked as soon as the first line of the page was there: with a
  picture that took 1.5 seconds, `expect lcp < 1s` saw 20 ms. It waits for what
  the page is loading now. [The guide](docs/guides/speed.md) says what happens
  when that takes too long.
- A click on a button that the page wires up a moment later is sent again. When
  the machine stood still for part of a second, that second click never came.

## [0.10.0] - 2026-12-29

### Added

- `fix` finds an element whose id was renamed. A step with `--selector "#id"`
  had no suggestions at all, and a `--testid` was compared with names only. Now
  the list has the page's new id, for `visible`, `count` and `wait` too. If the
  two ids have nothing in common, the ids that no test uses yet come first, and
  bitti asks you to look at the page before you take one.
- `lint` has a note for a check that can't notice a renamed id. A check such as
  `expect not --selector "#toast" visible` also passes when the page never has a
  `#toast`. The note comes when no other step needs that id; `lint` still ends
  with 0. [The docs](docs/concepts/waiting.md#checks-that-something-is-gone) say
  what to write instead.

### Changed

- Built on navigera 0.23.4.

### Fixed

- `fix --all` could point a step at another element, and the test then passed
  over a real defect: with the Add button gone, a click on "Add to cart" became
  a click on the link "Cart". It leaves a step alone now, and says why, when the
  suggestion could make it a different test. [The guide](docs/guides/fix-a-test.md#take-a-suggestion)
  has the rules. The same goes for `all` in the MCP tool `bitti_fix`. `--use`
  still takes any suggestion.
- One `click` was three on a page that keeps all mouse events to itself, such as
  a drawing board or a focus trap. It is one now.
- The skill said that any target has a `count`. It takes one `--selector`.

## [0.9.3] - 2026-12-28

### Changed

- Built on navigera 0.23.3.

### Fixed

- `goto` failed after 35 seconds when a part of the page was behind a name and
  a password, such as a picture or a frame. Chrome waited for a login in a
  window that nobody sees. The page opens without that part now.
- After a click on a link to a site that doesn't answer, a `get` or `is` with
  its own `--timeout-ms` took 72 seconds to fail. It ends at its limit now,
  and the report names the site.

## [0.9.2] - 2026-12-27

### Changed

- Built on navigera 0.23.2. Scenarios run as before. In a browser that
  chromedriver runs, `bitti navigera network` lists the page that a redirect
  led to. It could be missing.

### Fixed

- Installed from npm in the first minutes after a release, bitti could be
  missing its binary, and every command said `no prebuilt binary`. npm had
  served `@getbitti/bitti` before the package for your system.
  `@getbitti/bitti` is published last now, once npm serves the others.

## [0.9.1] - 2026-12-27

### Changed

- Built on navigera 0.23.1. The first click after typing waits for what it
  does, as any other click does.

### Fixed

- `expect no errors` could pass although the page had just failed: right
  after typing and a click, when the page's script ran for more than a tenth
  of a second or failed a moment later. The click waits for what it does now,
  and the check for the page to answer. It says so when the page stays too
  busy.

## [0.9.0] - 2026-12-26

### Changed

- Built on navigera 0.23.0. Two kinds of steps that did nothing and passed
  are errors now: `fill` on a checkbox or a button, and `upload` of two
  files to a field that takes one.
- `set locale` also sets the language that a page and its site see. It
  changed number and date formats only.
- The `note:` under a failure says when the page is to blame: it didn't open,
  its site is silent or answered with an error such as 500, or its script
  threw an error or hangs.
- Messages no longer advise steps that a `.bt` file can't have, such as
  `click 12` or `quit`.
- The docs are written anew: a short page for each task, and a reference
  that names every option, step and check. Each example is run in CI and has
  to print what its page says.
- `bitti trace` without a folder shows the latest run, as its help says, and
  `bitti trace 7` shows line 7 of it.
- Suggestions fit the step: a `fill` is offered fields, a `select` lists and
  a `check` boxes. For a click, a button comes before a field, and before a
  heading or a text that can't be clicked.
- `print` shows a plain text too, such as `print "got here"`.
- The HTML report is easy to read in dark mode, and its times line up.
- A recording begins with a line that says what to do with it.
- `bitti run --help` names `--allow-only`, and says when `BITTI_BASE_URL`
  counts.
- `bitti lint` warns of files that steps read and that aren't there: for
  `upload`, `state load`, an `http` body and others.
- `expect accessible` looks less often while it fails. On a small page that
  is 9 times in its 5 seconds, where it was 113 times.

### Fixed

- `expect no errors` right after `type` and `click` could pass although the
  click's script had failed. It sees that error now, and fails at once instead
  of after 5 seconds.
- In a run of several files, each one goes to its own `base`. The later ones
  went to the site of the first.
- Two files can each have an `auth` of the same name. The scenarios of the
  second one started signed in as the user of the first.
- `bitti run tests | head` runs to its end. It crashed when nobody read its
  output any more.
- A report or a recording gets its folder when there is none. When a report
  or a trace can't be written, the run says so and ends with exit code 2. It
  ended with 0, and the file was missing.
- When the disk is full, `bitti run tests > results.txt` still writes its
  reports, says what was lost and ends with 2. It crashed.
- `--scenario-timeout-ms` and `--global-timeout-ms` end the step that is
  running, whatever it waits for. A `goto` to a server that doesn't answer,
  a `wait --ms` and a sign-in went on for up to 35 seconds.
- Ctrl-C, or a CI job that is stopped, ends Lightpanda too. One was left
  running for each worker.
- `state load me.json` finds the file that `state save me.json` wrote. It
  looked only beside the test, and the file is saved where the run started.
- `if json schema user.json` and `handoff until js --file ready.js` look for
  the file beside the test, as all other steps do.
- `goto` to a page that breaks off halfway fails at once. It waited 35
  seconds.
- When the page can't answer, because its site is silent or its script hangs,
  a failed step is reported up to 55 seconds sooner, and with the page's
  address. The address was missing.
- `reload`, `back`, `forward` and `tab-new` keep to their `--timeout-ms`. They
  waited up to 35 seconds, whatever it said.
- A `route` also answers the first requests of a tab that a link opens. They
  went to the real server.
- After `state load`, a sign-out holds. The next page was signed in again.
- `state save` keeps the `localStorage` of every site the scenario has been
  on. It kept that of the open tabs only.
- `set credentials` with a wrong password sends it to the site once. It went
  out some 30 times, enough to lock an account.
- Behind a proxy that wants a login, pages open. The login comes from the
  proxy's address, as in `http_proxy=http://ada:secret@proxy.example.com:3128`.
- In a container without a locale, `upload` takes a file whose name has an
  accent or isn't in Latin letters. The page got no file.

## [0.8.0] - 2026-12-23

### Changed

- Built on navigera 0.21.0. Scenarios run as before. The built-in
  `bitti navigera` is navigera 0.21.0, so it gains what navigera changed
  since 0.20.0. Its default output says the same in fewer tokens: a table
  row or a paragraph with links is one line, and `start` prints the
  session's name alone. What an action changed in a table is told by row.
  A command that needs an open page, typed without a session, is refused
  at once with exit code 2 and told how to start one, where it ran in a
  blank browser of its own.

### Fixed

- From navigera 0.21.0: an error the page threw once a click's request was
  answered is said by the click, `wait --text` also takes the name of a
  visible control, and a click no longer makes its own element
  `clickable`.

## [0.7.0] - 2026-12-19

### Changed

- Built on navigera 0.20.0. Scenarios run as before. The built-in
  `bitti navigera` is navigera 0.20.0, so it gains what navigera changed
  since 0.19.1: a read after a change prints again only what the change
  reached, a click after a read skips an event-loop turn when nothing it
  queued is still to run, `fill` is one round trip shorter, a small page
  is read from Chrome's snapshot, and a Firefox, Safari or WebDriver read
  that repeats the last one prints it again instead of anew. Its fixes
  come too: what an action changed names the right element when several
  lines read the same, and `start` no longer keeps a caller that reads
  its output to the end waiting.

### Fixed

- serde 1.0.230: 1.0.229, which the lockfile had, was yanked upstream.

## [0.6.0] - 2026-12-07

### Changed

- Built on navigera 0.19.1. Scenarios run as before. The built-in
  `bitti navigera` is navigera 0.19.1, so it gains what navigera added
  since 0.18.0: Chrome spoken to in CBOR over its pipe, a scoped `ax`
  that reads only its scope, fewer round trips per click, `ax` on
  Firefox, Safari and WebDriver servers as Chrome prints it, and an
  answer that names a document which is not the page asked for.

### Security

- serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650). navigera turns
  on serde_json's `raw_value`, which both advisories need; with 1.0.154 a
  1.7 MB crafted JSON value aborts the process with a stack overflow,
  1.0.157 returns an error.

## [0.5.0] - 2026-11-25

### Added

- A failure after a submit the browser held back says so: when a click or
  `press Enter` didn't send its form because fields failed their checks
  (`required`, `type=email`, `pattern`, ...), the failure's `note:` names
  them with the browser's own messages (navigera's `not_submitted`), as it
  does for a click that changed nothing. The next check used to fail with
  only "it isn't on the page".

### Changed

- Built on navigera 0.18.0. Scenarios run as before. The built-in
  `bitti navigera` is navigera 0.18.0, so it gains what navigera added
  since 0.15.0: Firefox's `network` and `route`, screencasts over
  WebDriver BiDi, request bodies on BiDi, the Obscura and Moli engines
  (experimental), a submit the form's checks hold back named as
  `not_submitted`, and Enter in a form without a needless navigation wait.

## [0.4.0] - 2026-11-18

### Changed

- Built on navigera 0.15.0. Scenarios run as before. The built-in
  `bitti navigera` is navigera 0.15.0, so it gains the WebDriver
  engines (Firefox, Safari, chromedriver classic and BiDi), `ax --grep`
  with its containing title, and the redirect URLs decoded in `ax`.

- Screenshots are decoded with png 0.18 (was 0.17): the same pixels,
  from its newer inflate and unfiltering code. A PNG whose image is too
  large to hold in memory is refused as not a PNG.

### Fixed

- `expect download` waits at least 30 s for the file unless its line
  says `--timeout-ms` (it waited the run's expect timeout, 5 s). A
  browser's first download begins only once its profile's history
  database is made, which on a slow disk takes seconds: with each disk
  sync held 1.5 s, 16 s for the first download and 50 ms for the next.
  Windows runners missed the first download of a fresh browser this way
  about once in 30 runs (both of two browsers started together, once).

- `expect js --file`: a file whose code threw a SyntaxError as it ran
  (`JSON.parse` of bad text, an invalid selector) was run a second time
  as a function body, and the step reported that run's error. It runs
  once now, in the form navigera's `eval` finds it parses (an
  expression, statements, or an async function's body that `return`s
  its answer), and its own error is the step's.

- `expect screenshot`: a still page that differs from its baseline is no
  longer reported as "the page never settled: still changing". That is
  said only when two captures in a row differed while the expectation
  waited; when they agreed and the time ran out before the page had
  been quiet for 500 ms, the message says the time was too short. The
  time it names is the whole wait, not what the last look had left.

## [0.3.3] - 2026-11-15

### Changed

- Built on navigera 0.14.1. Scenarios run as before. The built-in
  `bitti navigera` reads more of what agents write as meant: grep's own
  flags and alternation around `--grep`, `ax --selector main --grep
  word`, and a role word the tree prints as `--selector`. A failed `eval
  fetch` names `http`, and a click held back by a cover names the
  commands that dismiss it.

## [0.3.2] - 2026-11-14

### Changed

- Built on navigera 0.14.0. Scenarios run on Chrome exactly as before:
  nothing in the format, the runner or its reports changes. The built-in
  `bitti navigera` is navigera 0.14.0, so it gains `cdp` (any Chrome
  DevTools Protocol command, for what no navigera command covers) and
  navigera's experimental Firefox, Safari and WebDriver engines. A `.bt`
  file does not select an engine yet.

## [0.3.1] - 2026-11-13

### Changed

- Built on navigera 0.13.1. A browser bitti starts makes two fewer
  requests to Google at every start, whatever the scenario opens: the
  list of on-device AI models from the update server (Chrome 154 to 156
  have no switch for it and still ask) and, headless, whether the user
  may use the address bar's AI mode.

## [0.3.0] - 2026-11-13

### Changed

- Built on navigera 0.13.0. A step reaches the browser in fewer round
  trips (a click after a look 20 commands to 13, a fill 6 to 5) and
  navigera's page scripts are compiled once per page instead of on every
  call. In navigera's bench on one runner ([run 43491069940](https://github.com/andrey-usa/navigera/actions/runs/43491069940)), against
  the commit before that work: a fill, fill, click, read batch 39.4 to
  26.3 ms, a click 13.9 to 13.2 ms, a submitting click 13.1 to 10.5 ms.
- From navigera: a browser bitti starts no longer asks Google for the
  time or opens a connection to the search engine at every start; a
  visible window (`--headed`) shows no search engine choice screen and
  no "restore pages?" bubble.

## [0.2.1] - 2026-11-12

### Security

- A secret with a `"`, a `\` or another character JSON or a URL writes
  differently was masked in the printed report but stood escaped in
  `trace.jsonl`, and percent-encoded in a failure's URL. Each written
  form of a `${secret:…}` value is now replaced by `***`.
- From navigera: a cookie an `http` step's answer sets is taken only for
  the answering host or a parent of it (another site's `Domain` was
  stored as given), and a `Domain` cookie now reaches the subdomains it
  names.
- The screenshot taken for each traced step passed through the shared
  temp directory under a name another account on the machine could guess
  (`bitti-step-<pid>-<n>.jpg`), readable by all. It now goes through this
  user's own temp directory (`navigera-<uid>`, mode 0700).

### Fixed

- The GitHub action's source build (a runner with no release binary, or
  `version: source`) checked navigera out at a branch that no longer
  exists and stopped on git's `pathspec` error. `navigera-ref` defaults
  to `next`, and a ref navigera does not have is named in the error.

### Removed

- A failing step no longer asks a decision model for the element it
  meant (`TYPESAFE_API_KEY` or `NAVIGERA_DECIDER_URL`): navigera dropped
  its decision model, which saved agents no turn and cost more in its
  measurements. "nearest on the page" lists bitti's own ranking, as it
  always did without a model.

## [0.2.0] - 2026-11-10

### Fixed

- A time limit that ran out is named exactly: `--global-timeout-ms 150`
  read "the run's 0.1 s" in the failing step and "0.15 s" in the line
  about the scenarios not run, and a 40 ms limit read "0.0 s". Both say
  `0.15 s` and `0.04 s` now.
- A `step "…"` pattern containing `"` or `\` never matched its
  `.feature` step: the run stored the pattern Debug-escaped and matched
  against the escaped text. It matches as written now.
- A step pattern may hold at most 32 placeholders. Each one is three
  capture groups in the compiled regex, so a pattern with hundreds
  compiled into gigabytes (800 took 2.7 GB and 16 s) before it could be
  refused; it is refused at the definition now.

### Changed

- `--workers` defaults to `auto` (half the CPUs, at most 8, never more
  than there are scenarios) instead of 1, as Playwright Test does. Each
  worker is a browser context in the one shared browser. Scenarios that
  must run alone keep `@serial`; `--workers 1` (or `workers = 1` in
  `bitti.toml`) gives the old order. `--electron`, `--attach` and a
  `pause` step still run one at a time, and say so only when
  `--workers` was given.
- A file named by `use` is read and parsed once per run, however many
  `.bt` files use it; each step pattern is compiled once per run, and
  navigera reads each shared step once. `bitti lint` on generated suites
  takes 56.7% fewer instructions than 0.1.0 on the small one and 81.2%
  fewer on one 4 times its size, which costs 4.50 times the small one's
  work instead of 10.34 (cachegrind, [gate run
  42723794673](https://github.com/andrey-usa/bitti/actions/runs/42723794673)).

### Added

- `expect inp < 200ms`: interaction to next paint, the slowest of the
  scenario's interactions on the page so far, beside `lcp`, `fcp`,
  `ttfb`, `load` and `cls`. Every budget now reads navigera's `vitals`,
  and a miss names the element behind it (`expect lcp < 2.5s`: `3120
  (#hero)`). Chrome keeps only interactions of 104 ms or more, so a
  budget of 104 ms or more is decided either way and one under it is
  refused.
- `expect accessible` runs navigera's `a11y`: axe-core in a world of
  its own in the page, which never sees a `window.axe`, and one copy of
  it, stored deflated in navigera, where bitti carried its own 652 KB.
  Messages are as before.
- `@serial` (or `@exclusive`): a scenario that runs while no other one
  does, for one that changes what the others read. With `--workers` the
  others run in parallel first, then each `@serial` one alone.
- `${totp:NAME}`: the code an authenticator app shows now, for a
  sign-in's second step, from a secret (the environment or `--secrets`)
  holding its base32 key or `otpauth://` URI, masked like one.
- From navigera: `passkey on` (a virtual authenticator: passkey sign-up
  and sign-in with no person or phone), kept by `state save` and so by
  `auth`; `set cpu 4` (a slower phone's main thread); `screenshot` of one
  element.

## [0.1.0] - 2026-11-08

The first release.

### Added

- `record`: a click that takes its page or its element away (a link, a
  banner's Accept) is written as a link's or button's role and name, and
  a field's step by its role and its label's own words (not a select's
  options), when `locate` can't finish first; before, such a click was
  sometimes recorded as `--text`.
- `--video on-failure|all` (also `video` in bitti.toml): what the page
  showed, frame by frame with the time of each, in the scenario's
  evidence (`video/index.html` plays it), named in the console and JSON
  lines and linked from `--html`.
- API tests with no browser: a scenario of `http`, `exec` and checks of
  their answers runs without Chrome, and a run of only such scenarios
  starts none. `http` sends `--form`, `--multipart`, `--query`, `--user`
  `--bearer` and `--graphql` (an answer with `errors` fails), keeps a cookie jar per scenario (an API sign-in can be
  an `auth` that page scenarios start from), and is answered by `expect
  time`, `json … count`, `json … schema` (a schema file, or one inside an
  OpenAPI document: `openapi.json#/components/schemas/Item`), `json … snapshot`
  (`--update-snapshots`) and `print`. The HTTP client is built in
  (navigera's, over rustls), with kept-alive connections: about a
  millisecond a request to a local server, where a `curl` process took
  6-10.
- `clock` steps (navigera's): a page's dates and timers start at a given
  time, paused or flowing, and run forward on command, so a session
  timeout or a countdown is tested in milliseconds.
- `--scenario-timeout-ms`: the most a scenario's steps may take, each
  step's wait cut at what is left (`@slow` triples it), and
  `--global-timeout-ms` for the whole run.
- `retry` blocks, a `pause` step, `--slowmo <ms>`, tag expressions,
  `--grep-invert`, `--max-failures`/`-x`, `--last-failed`, and `@skip`,
  `@fixme`, `@only` (`--forbid-only`, on under CI) and `@slow`.
- `bitti run --watch` runs the scenario files, then runs again each
  one that changes, until Ctrl-C.
- `bitti merge <dir|file.jsonl>...` joins the `--reporter jsonl`
  output of shards into one console summary, one `--junit` and one
  `--html`.
- A `set permissions grant|deny|reset <name>…` step (navigera's) is
  documented, and `set device` knows 55 devices.
- `--trace` keeps each step's page: an ax tree and a JPEG of the viewport
  per step beside `trace.jsonl`, shown by `bitti trace <dir> <line>`,
  and `--html` shows a traced scenario's steps as a timeline that opens
  to them.

- Plain-text web tests (`.bt`) and Gherkin `.feature` files that run on real
  Chrome through navigera, in one native binary with no Node.
- `bitti run` (workers, a browser context per scenario, retries,
  `--repeat` and `--shuffle`, traces), `lint` and `list`.
- Writing tests from what was done in a browser: `record`, and
  `from-session` from a navigera session's history.
- `fix`: a failing step's nearest matches on the page, written into the
  file with `--use`.
- `trace` for a recorded run, `skill` (the agent skill), `mcp` (an MCP
  server with navigera's browser tools and bitti's own), and
  `bitti navigera …`, navigera itself, built in.
- A GitHub Action (`action.yml`) and a container image (`Dockerfile`).
- `--electron <app>` (`electron` and `electron_args` in `bitti.toml`):
  scenarios test an Electron desktop app's windows, a fresh app per
  scenario, one at a time. `expect js --main "<code>"` checks the app's main
  process; `eval --main` runs code there as a step.
- `--attach <port|ws://…>` (`attach` in `bitti.toml`): run against a
  browser or an Electron app already running with a DevTools port. An app
  attached to isn't restarted between scenarios (they go on where the one
  before left it) and keeps running after the run; one worker.
- `help` and `--help` print the usage, as running it bare does.
- `expect request … body` + a comparison: the last matching response's
  body as text, for a response that isn't JSON or a check on its wording.
- `expect js --file <script.js>` [+ a comparison]: a check from a file next
  to the `.bt` (an expression, or a function body that `return`s its
  answer), for one across rows or too long to quote on a line.
- `bitti <command> --help` prints that command's usage and options.
- `print <command>`: a step that shows a read command's result (a value,
  a locator's text, the page's tree) under its scenario in the run's
  output, checking nothing and waiting for nothing.
- `lint` refuses what would fail only in the run: `set NAME = value` under
  a scenario (a file's variable sits at the top; a step `set` is the
  browser's), flags that can't go together (`--text` with `--nth`), and a
  `set` of a setting the browser doesn't have.
- The agent skill (`bitti skill`) leads with the loop that costs an
  agent least: write the scenario from the task, `lint`, run, and fix from
  the failure, which names the closest elements as locators; then `print`,
  one browser session with `--raw` for looking, and `from-session`. It is
  shorter, every example in it runs as shown, and it says nothing of MCP.
- A failure's note that a click changed nothing is left out once a check
  after the click has held (the page did answer it).
- `lint` also refuses a second `base` line (the last one used to win
  silently) and a `js --file` script that isn't there, under `if` and
  `optional` too, where it read as a check that didn't hold. A repeated
  scenario name says where the first is; `use` of a missing file says
  where it is looked for, without `(os error 2)`.
- `if expect text "…"` is the same as `if text "…"`: the word is optional.
- An `if` on `js --file` finds its script next to the `.bt`, as `expect`
  does, from any directory.
- An `expect` that cuts a long value says how many characters it left out
  and that a `print` step shows the value whole; a quote left open says
  how to write one inside quotes and shows the line.
- `expect js` is bounded by its step's time: a script that never settles
  fails at 5 s (or `--timeout-ms`), saying so, not after 35 s with a
  DevTools method name. An `optional` step that did not hold shows as
  `skip` in a trace and its HTML; `bitti trace <dir> <line>` says when
  there is no such line, and a directory that isn't there says so.
- With a `[server]`, the browser starts while the app does instead of after
  it answers, so its launch is off the run's critical path (a bench-site
  run with a server that takes 1.5 s: 6.8 s -> 6.5 s here; 7.3 s -> 5.9 s
  on a slower machine). A server that fails to start also closes the
  browser. `BITTI_PHASES=1` prints where a run's time goes.
