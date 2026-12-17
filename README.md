# Wonkka Rust SDK

The official client for the [Wonkka API](https://wonkka.app/developers). It is
blocking (no async runtime) and needs Rust 1.88 or later.

```bash
cargo add wonkka
```

```rust
use wonkka::{OrdersListParams, Wonkka};

fn main() -> Result<(), wonkka::Error> {
    let wonkka = Wonkka::new(std::env::var("WONKKA_API_KEY").expect("WONKKA_API_KEY"));

    let orders = wonkka.orders().list(&OrdersListParams {
        status: Some("confirmed".into()),
        ..Default::default()
    })?;
    for order in orders.data {
        println!("{} {}", order.reference, order.total.amount);
    }
    Ok(())
}
```

A key that starts with `wk_test_` talks to the sandbox: no money moves and no
real customer is written to.

## Options

`Wonkka::builder(key)` takes the options and `build()` gives the client:

```rust
use std::time::Duration;
use wonkka::Wonkka;

let wonkka = Wonkka::builder(key)
    .timeout(Duration::from_secs(10))
    .max_retries(5)
    .build();
```

| Option        | Default                     | What it is                                    |
| ------------- | --------------------------- | --------------------------------------------- |
| `base_url`    | `https://api.wonkka.app/v1` | Where the API answers: `https`, or `http` on `localhost`. |
| `timeout`     | 30 seconds                  | How long to wait for each answer.             |
| `max_retries` | 2                           | How many times a failed request is sent again. |

## Retries

A request that got no answer (the connection failed or the timeout passed),
or that the API answered with 408, 429, 500, 502, 503 or 504, is sent again,
up to `max_retries` times; `max_retries(0)` never retries. Before each retry
the client waits what the API asked for in `Retry-After`, or a growing while
of its own.

Every request that is not a `GET` carries an `Idempotency-Key`, a random UUID
made once per call and sent unchanged on each retry. A write whose answer was
lost is answered again by the API, never applied twice.

## Calls and types

Every resource is a method of the client and every endpoint a method of its
resource: `wonkka.products().retrieve(id, &params)`,
`wonkka.orders().record_payment(id, &body)`. The arguments are, in this
order, the id, the body and the query, each only where the endpoint takes
it. A query is a `...Params` struct with every field optional, so
`&Default::default()` sends none.

Every object of the API is a struct. A value that is one of a few strings
(`status`, `type`) is a `String`, with its values listed in the field's
documentation; a value that can be one of several objects (an event's
`data`) is a `serde_json::Value`. A field the API may answer as `null` is
an `Option`.

All of them implement `Default`, so a body only names what it sends:

```rust
use wonkka::{ProductSyncRequest, ProductWrite};

wonkka.products().sync(
    &ProductSyncRequest {
        products: vec![ProductWrite {
            external_id: "LAV-5L".into(),
            stock: Some(Some(12)),
            ..Default::default()
        }],
    },
    &Default::default(),
)?;
```

### Leaving a field out, or clearing it

On a write, a field that may be left out is an `Option`: `None` is not sent
and the API leaves the value as it is. Where the API also takes `null` to
clear the value, the field is an `Option<Option<T>>`:

| Value               | Sent             | Meaning           |
| ------------------- | ---------------- | ----------------- |
| `None`              | nothing          | leave it as it is |
| `Some(Some(value))` | `"field": value` | set it            |
| `Some(None)`        | `"field": null`  | clear it          |

```rust
use wonkka::CustomerWrite;

wonkka.customers().sync(
    "ext:C-1",
    &CustomerWrite {
        name: Some(Some("Paula".into())),
        email: Some(None), // removes the email
        ..Default::default()
    },
    &Default::default(),
)?;
```

## Every page of a list

`paginate` asks for one page after another and yields their items. The
closure is given the cursor of the page to ask for:

```rust
use wonkka::{paginate, ProductsListParams};

for product in paginate(|cursor| {
    wonkka.products().list(&ProductsListParams {
        limit: Some(100),
        cursor,
        ..Default::default()
    })
}) {
    println!("{}", product?.name);
}
```

## Errors

Every call returns `Result<_, wonkka::Error>`. A request the API refuses is
`Error::Api`, with its `code`, `message`, `status`, `request_id` and
`issues`. Branch on the `code`, which never changes; the `message` is for
people. `Error::Connection` is a request that never got an answer, once the
retries ran out: it holds a `ConnectionError`, whose `source()` is the cause.
`Error::Decode` is an answer that is not the JSON that was expected.
`Error::Request` is a call that was not sent: an id that cannot be one (`.`
or `..`), or a base URL that would carry the key in the clear.

```rust
use wonkka::{Error, OrderProgress};

let progress = OrderProgress { status: "ready".into() };
match wonkka.orders().progress(order_id, &progress) {
    Ok(order) => println!("{}", order.status),
    Err(Error::Api { code, .. }) if code == "order.cannot_move" => {}
    Err(Error::Connection(error)) => eprintln!("Wonkka did not answer: {error}"),
    Err(error) => return Err(error),
}
```

## Webhooks

`verify_webhook` checks the signature against the raw body and returns the
event. It fails with a `WebhookError` when the request does not come from
Wonkka, was altered, or is older than the tolerance. The headers can be a
`HashMap`, a `BTreeMap`, or a slice or `Vec` of `(name, value)` pairs of
strings; the names are matched in any case.

```rust
use wonkka::{verify_webhook, DEFAULT_WEBHOOK_TOLERANCE_SECS};

let secret = std::env::var("WONKKA_WEBHOOK_SECRET").expect("WONKKA_WEBHOOK_SECRET");
let event = verify_webhook(&raw_body, &headers, &secret, DEFAULT_WEBHOOK_TOLERANCE_SECS)?;
if event.r#type == "order.created" {
    let order: wonkka::Order = serde_json::from_value(event.data.unwrap_or_default())?;
}
```

The client is generated from the API's contract, so its methods and types
are always the ones the API answers with.
