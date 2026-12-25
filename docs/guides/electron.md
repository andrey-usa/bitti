# Test an Electron app

The same tests run on a desktop app built with Electron. Its windows act like tabs.

```bt
# tests/orders.bt
scenario "An order can be saved"
  fill --label Customer Ada
  fill --label Quantity 3
  click --role button --name "Save order"
  expect text "Saved A-1003 for Ada"

scenario "Settings open in a window of their own"
  click --role button --name Settings
  expect title is Settings
  click --role button --name Close
  expect title is Orders
```

<!-- not run -->
```console
$ bitti run tests --electron ./my-app
```

There is no `goto`: a scenario starts in the app's first window. A window that the app opens becomes the current one, and when it closes, you're back in the one before.

Each scenario starts the app anew, so nothing is left over from the last one. They run one after the other.

## What to give `--electron`

| You have | You write |
|---|---|
| The app's folder, or its main script | `--electron ./my-app`. It runs with the Electron in its `node_modules` |
| A packaged app | The path to its program |
| A macOS app | The path to the `.app` |

Arguments for the app go in `--electron-arg`, once for each: `--electron-arg=--dev`. To write all this down once, put `electron` and `electron_args` in [bitti.toml](../reference/config.md).

## Check the main process

With `--main`, code runs in the app's main process. A function gets the `electron` module:

```bt
  expect js --main "({ app }) => app.getName()" is orders
  expect js --main "({ BrowserWindow }) => BrowserWindow.getAllWindows().length" is 2
```

## An app that is already running

Start your app with a debugging port, then attach to it:

```sh
npm start -- --remote-debugging-port=9222
bitti run tests --attach 9222
```

The scenarios run one after the other in that one app. Each goes on where the last one stopped, and the app stays open at the end.

`--attach` works with a Chrome that is already running too. There each scenario has clean cookies and tabs of its own.

> [!NOTE]
> On a Linux machine without a screen, such as in CI, put `xvfb-run` before the command.
