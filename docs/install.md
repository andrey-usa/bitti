# Install bitti

## Check that it works

<!-- run -->
```console
$ bitti --version
bitti 0.10.1
```

Next: [your first test](tutorial.md), about five minutes long.

## The browser

bitti runs your tests on the Chrome, Chromium or Edge that is on your computer. A server often has none. This downloads the build Google makes for work without a window:

```sh
bitti navigera install-browser
```

[API tests](guides/api-tests.md) need no browser at all.

## Where it runs

| System | Processor |
|---|---|
| Linux, any distribution | x86-64 and Arm64 |
| macOS | Apple silicon and Intel |
| Windows | x86-64 |

bitti is one file, and it needs nothing else: no Node, no driver, no service in the background. Every way to install it brings the same program.

## Update or remove

| Installed with | Update | Remove |
|---|---|---|
| pip | `pip install -U bitti` | `pip uninstall bitti` |
| uv | `uv tool upgrade bitti` | `uv tool uninstall bitti` |
| npm | `npm install -g @getbitti/bitti@latest` | `npm uninstall -g @getbitti/bitti` |
| Homebrew | `brew upgrade bitti` | `brew uninstall bitti` |
| Scoop | `scoop update bitti` | `scoop uninstall bitti` |
| The archive from a release | Put the new file in its place | Delete the file |

To run it in a workflow or a container, see [Run your tests in CI](guides/ci.md) and [Run in a container](guides/container.md). To build it yourself, see [Contributing](../CONTRIBUTING.md).
