# Sign in once

An `auth` block says how to sign in. A scenario that starts with `as` begins signed in, so your tests don't fill in the same form again and again.

<!-- run -->
```bt
# tests/account.bt
base http://localhost:3000

auth customer
  goto /login
  fill --label Email demo@acme.test
  fill --label Password ${secret:SHOP_PASSWORD}
  click --role button --name "Sign in"
  expect text "Signed in as"

scenario "A customer sees their orders"
  as customer
  goto /account
  expect text "Your orders"
  expect --selector "#orders tr" count > 0

scenario "A customer stays signed in while shopping"
  as customer
  goto /shop
  goto /account
  expect text "Signed in as demo@acme.test"
```

```sh
# secrets.env
SHOP_PASSWORD=hunter2
API_PASSWORD=hunter22
```

```console
$ bitti run tests --secrets secrets.env
PASS  tests/account.bt:10  A customer sees their orders  (335 ms)
PASS  tests/account.bt:16  A customer stays signed in while shopping  (362 ms)
2 passed, 0 failed in 819 ms
```

The block runs once in a run, when the first scenario asks for it. Each scenario still has a clean browser of its own, with a copy of the cookies and storage that signing in left.

For more than one user, write a block for each, such as `auth customer` and `auth admin`.

## Keep passwords out of the test

`${secret:NAME}` takes its value from the environment, or from the file you name with `--secrets`. The environment wins. bitti prints the value as `***`, in the terminal and in every report.

> [!WARNING]
> Keep `secrets.env` and the `.bitti` folder out of git. bitti saves the signed-in cookies in `.bitti/auth/`.

## Keep the sign-in between runs

While you write a test you run it every minute, and signing in takes time. Write `auth customer ttl 30m`, and later runs use the saved sign-in until it's 30 minutes old. `s`, `h` and `d` work too. When you change the steps of the block, bitti signs in anew.

## Sign in without the page

If your site has an API for signing in, use it. That takes a few milliseconds, and the page starts signed in all the same:

```bt
# tests/api-account.bt
base http://localhost:8000

auth ada
  http POST /api/login --form user=ada --form password=${secret:API_PASSWORD}

scenario "Signed in through the API"
  as ada
  goto /api/profile
  expect text ada
```

<!-- passes: bitti run tests/api-account.bt --secrets secrets.env -->

[Test an API](api-tests.md) has more on `http`.

## Second steps

A code from an authenticator app is `${totp:NAME}`:

```bt
  fill --label "Authentication code" ${totp:SHOP_TOTP}
```

`SHOP_TOTP` is a secret like the others. It holds the key that the site shows under its QR code, or the whole `otpauth://` address in it.

For a passkey, put the step `passkey on` before the page asks for one. The browser then answers as a phone or laptop would, with nobody there.

When the site has a password box of the browser's own instead of a form, give the step `set credentials ada ${secret:PASSWORD}` before the first `goto`.

## When it takes a person

Some sign-ins need you, for example to solve a puzzle. `handoff` waits for that:

```bt
  handoff until url ends-with /account
```

If the page is already there, the run goes straight on. Otherwise the browser comes on screen, and bitti waits up to 5 minutes. `--timeout-ms` sets another limit. On a machine without a screen the step fails and says so.
