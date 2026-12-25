# Browsers

bitti runs your tests on Chrome, the full-featured browser that most of your visitors have.

It uses the Chrome that is installed on your computer, hidden. Your own windows, cookies and passwords stay untouched, because each run has an empty profile of its own.

| You want | Write |
|---|---|
| To watch | `--headed` |
| Another Chrome, Chromium, Edge or Brave | `--chromium <path>` |
| A Chrome, if there is none | `bitti navigera install-browser` once |
| A Chrome that is already open | `--attach 9222`, when it runs with `--remote-debugging-port=9222` |
| A desktop app | [`--electron`](../guides/electron.md) |

With several of them installed, [navigera's page on browsers](https://navigera.dev/concepts/browsers.html#which-chrome-it-picks) says which one is taken.

## Phones and tablets

A step can turn the browser into another device, with its screen size and touch:

```bt
  set device "iPhone 16 Pro"
  goto /
```

`bitti navigera set device --help` lists them. For only a size, use `set viewport 390 844`. This is Chrome acting like a phone, so it finds mistakes in your layout, and not those of another browser.

You can set more in the same way:

```bt
  set media dark
  set locale de-DE
  set timezone Europe/Berlin
  set geo 52.52 13.405
  set permissions grant geolocation notifications
```

The next scenario starts without them.

## Lightpanda, for quick checks

[Lightpanda](https://github.com/lightpanda-io/browser) is a light browser that needs little memory. It draws nothing, so it suits tests that click, fill in and read text:

```sh
bitti run tests --engine lightpanda
```

Screenshots, `hover`, new tabs and anything about positions on the screen need Chrome. Support for Lightpanda is experimental.
