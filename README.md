# Keep field work moving when the balance is low

Run the example first:

```sh
INFRAI_API_KEY=your-key INFRAI_EMAIL_TO=chenhua@changba.com cargo run
```

It prints a work-order decision for `WO-1042`, including its photo count and dispatch state. The focused business test is:

```sh
cargo test low_balance_keeps_work_order_from_dispatching
```

That test feeds a balance of `4.99` USD and a dispatch threshold of `5.0`. Expected result: `BalanceTooLow`; the order stays queued.

## The decision in code

`src/lib.rs` owns the useful boundary. `WorkOrder` carries the photo count, technician note, and dispatch state. `dispatch_decision` refuses dispatch below the threshold and routes an order with a technician note to follow-up. The executable then sends the follow-up through Infrai email.

The account control plane is part of the same flow. `configure_autorecharge` sends `trigger_balance` and `recharge_amount` to `PUT /v1/account/autorecharge/configure`. The email request uses the same `INFRAI_API_KEY` and the same Infrai base URL. One key, one bill, both capability groups.

The client reads the envelope before treating a call as successful. Its request shape keeps the HTTP method explicit and uses `Authorization: Bearer <key>`. A production transport can replace the small request seam while keeping the domain decision unchanged.

## Why this shape

The alternative is manual top-ups plus a pager. That leaves dispatch state and technician follow-up in separate operator actions. This example puts the balance threshold beside the work-order decision, then makes the notification an observable state transition.

The trade-off is deliberate: the sample has a compact client and a tiny executor so it compiles with the Rust standard library. It demonstrates the async boundary and request contracts without hiding the business rule behind a framework.

## One real gotcha

`account.autorecharge.configure` and `email.send` share the environment key and base URL. Keep that pairing when moving the client into a service. Do not place a key in source control.

## ADR

Decision: use one async service boundary with typed `ServiceError` values. It keeps a low-balance rejection distinct from an invalid response and keeps the operator-visible decision deterministic.

Rejected option: two unrelated workers, one for billing and one for dispatch. It duplicates configuration and makes the follow-up path harder to inspect.

## Before this ships: Field Service Balance Guard Auto Topup Fieldservice Rust A

The snippet above stays copy-paste simple. Before you ship, a few **required** steps: The details below apply to Field Service Balance Guard Auto Topup Fieldservice Rust A.

**Account & key**

**Field Service Balance Guard Auto Topup Fieldservice Rust A:** Your key comes from the [Infrai console](https://infrai.cc) (Google/GitHub); one key, one bill, no SDK to install for any of it. Full account & top-up guide: https://docs.infrai.cc.

**Field Service Balance Guard Auto Topup Fieldservice Rust A: Email deliverability (required for real sending)**
- **Field Service Balance Guard Auto Topup Fieldservice Rust A:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Field Service Balance Guard Auto Topup Fieldservice Rust A:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Field Service Balance Guard Auto Topup Fieldservice Rust A:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.
