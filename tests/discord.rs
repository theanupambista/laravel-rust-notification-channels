use laravel::http::client;
use laravel::notification;
use laravel::notification::Receives;
use laravel::testing::prelude::*;
use laravel_rust_notification_channels::{Discord, DiscordMessage, Embed};

const WEBHOOK: &str = "https://discord.com/api/webhooks/123/token";

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

struct User {
    discord_webhook_url: Option<String>,
}

impl Receives<Discord> for User {
    fn route(&self) -> Option<String> {
        self.discord_webhook_url.clone()
    }
}

struct DeployFinished {
    version: String,
    summary: String,
}

#[notification]
impl DeployFinished {
    #[via(Discord)]
    fn discord(&self, _user: &User) -> DiscordMessage {
        DiscordMessage::new(format!("Deployed {}", self.version))
            .username("Deploy Bot")
            .embed(
                Embed::new()
                    .title("Release notes")
                    .description(&self.summary)
                    .color(0x57F287)
                    .inline_field("Version", &self.version),
            )
    }
}

fn deploy(summary: impl Into<String>) -> DeployFinished {
    DeployFinished {
        version: "v1.2.0".into(),
        summary: summary.into(),
    }
}

fn subscriber() -> User {
    User {
        discord_webhook_url: Some(WEBHOOK.into()),
    }
}

#[laravel::test(app = create)]
async fn messages_are_posted_to_the_webhook(_app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests().with(WEBHOOK, 204);

    notification::to(&subscriber())
        .send(deploy("Faster search."))
        .await?;

    http.assert_sent(|request| {
        let body = request.data();

        request.url() == WEBHOOK
            && body["content"] == "Deployed v1.2.0"
            && body["username"] == "Deploy Bot"
            && body["embeds"][0]["title"] == "Release notes"
            && body["embeds"][0]["color"] == 0x57F287
            && body["embeds"][0]["fields"][0]["inline"] == true
            && body.get("avatar_url").is_none()
    });

    Ok(())
}

#[laravel::test(app = create)]
async fn users_without_a_webhook_are_skipped(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User {
        discord_webhook_url: None,
    };

    notification::to(&user)
        .send(deploy("Faster search."))
        .await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = create)]
async fn messages_over_discords_limits_fail_before_sending(_app: Application) {
    let http = client::fake();

    let error = notification::to(&subscriber())
        .send(deploy("x".repeat(4097)))
        .await
        .expect_err("an oversized embed should fail")
        .to_string();

    assert!(error.contains("embed description holds at most 4096 characters"));
    http.assert_nothing_sent();
}

#[laravel::test(app = create)]
async fn a_rejected_webhook_fails_the_send(_app: Application) {
    let _http = client::fake().with(WEBHOOK, 404);

    let result = notification::to(&subscriber())
        .send(deploy("Faster search."))
        .await;

    assert!(result.is_err());
}

#[laravel::test(app = create)]
async fn the_fake_exposes_the_built_message(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = subscriber();

    notification::to(&user)
        .send(deploy("Faster search."))
        .await?;

    notifications.assert_sent_to_where::<DeployFinished>(&user, |sent| {
        sent.message::<Discord>().is_some_and(|message| {
            message.content.as_deref() == Some("Deployed v1.2.0") && message.embeds.len() == 1
        })
    });

    Ok(())
}
