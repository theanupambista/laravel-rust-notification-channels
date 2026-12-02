# laravel-rust-notification-channels

Extra notification channels for [Laravel for Rust](https://crates.io/crates/laravel-rust).

| Channel | Feature | Route |
| --- | --- | --- |
| Discord | `discord` (default) | Webhook URL (`String`) |

## Installation

```shell
cargo add laravel-rust-notification-channels
```

Channels register themselves, so there is no service provider to add.

## Discord

Give the notifiable a route, then build a message in a `#[via(Discord)]` method:

```rust
use laravel::notification;
use laravel::notification::Receives;
use laravel_rust_notification_channels::{Discord, DiscordMessage, Embed};

impl Receives<Discord> for User {
    fn route(&self) -> Option<String> {
        self.discord_webhook_url.clone()
    }
}

#[notification]
impl InvoicePaid {
    #[via(Discord)]
    fn discord(&self, _user: &User) -> DiscordMessage {
        DiscordMessage::new(format!("Invoice #{} is paid.", self.invoice.id))
            .username("Billing")
            .embed(
                Embed::new()
                    .title("Payment received")
                    .color(0x57F287)
                    .inline_field("Amount", "$1,200.00"),
            )
    }
}
```

A method may also return a plain `String`. Messages are checked against Discord's limits
(2,000 characters of content, 10 embeds, 25 fields, 6,000 embed characters, ...) when the
notification is built, so an oversized message fails in your code and tests rather than on the
queue worker.

In tests, inspect the built message through the notification fake:

```rust
notifications.assert_sent_to_where::<InvoicePaid>(&user, |sent| {
    sent.message::<Discord>().is_some_and(|message| message.embeds.len() == 1)
});
```
