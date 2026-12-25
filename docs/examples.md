# Examples

Whole test files, for a small demo shop. They run for every change to bitti, so each of them works as it stands.

To try them, start the shop, which comes with [navigera](https://github.com/andrey-usa/navigera), and run them against it:

```sh
git clone https://github.com/andrey-usa/navigera
git clone https://github.com/andrey-usa/bitti
python3 navigera/bench/site/server.py --port 8000 &
bitti run bitti/examples/bench-site --base-url http://localhost:8000
```

## A cart, a search and a coupon

```bt
{{#include ../examples/bench-site/shop.bt}}
```

## Signing in

```bt
{{#include ../examples/bench-site/account.bt}}
```

## Rows of data, and shared steps

```bt
{{#include ../examples/bench-site/data.bt}}
```

The two flows are in `flows/account.bt`, so that every test file can use them:

```bt
{{#include ../examples/bench-site/flows/account.bt}}
```

## More

- [Your first test](tutorial.md) goes step by step.
- [40 scenarios on difficult pages](../bench/suite40/README.md) show how to handle slow pages, frames, downloads and more.
- [`job.yaml`](https://github.com/andrey-usa/bitti/blob/next/examples/kubernetes/job.yaml) runs tests in Kubernetes. [The guide on containers](guides/container.md) explains it.
