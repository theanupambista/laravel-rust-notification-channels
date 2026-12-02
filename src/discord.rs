use laravel::http::client;
use laravel::notification;
use serde::{Deserialize, Serialize};

/// Sends notifications to a Discord webhook URL.
#[derive(Clone, Copy)]
pub struct Discord;

#[notification::channel(name = "discord")]
impl Discord {
    async fn send(webhook_url: String, message: DiscordMessage) -> laravel::Result<()> {
        client::post(webhook_url)
            .json(&message)
            .ensure_successful()
            .await?;

        Ok(())
    }

    fn check(message: &DiscordMessage) -> laravel::Result<()> {
        message
            .validate()
            .map_err(|reason| laravel::abort_with(500, reason))
    }
}

/// A message posted to a Discord webhook.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DiscordMessage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub embeds: Vec<Embed>,
}

impl DiscordMessage {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: Some(content.into()),
            ..Self::default()
        }
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }

    pub fn avatar_url(mut self, url: impl Into<String>) -> Self {
        self.avatar_url = Some(url.into());
        self
    }

    pub fn embed(mut self, embed: Embed) -> Self {
        self.embeds.push(embed);
        self
    }

    fn validate(&self) -> Result<(), String> {
        let content = self.content.as_deref().unwrap_or_default();

        if content.is_empty() && self.embeds.is_empty() {
            return Err("a Discord message needs content or at least one embed".into());
        }

        at_most("message content", content, 2000)?;
        at_most("username", self.username.as_deref().unwrap_or_default(), 80)?;

        if self.embeds.len() > 10 {
            return Err("a Discord message holds at most 10 embeds".into());
        }

        for embed in &self.embeds {
            embed.validate()?;
        }

        let total: usize = self.embeds.iter().map(Embed::text_length).sum();

        if total > 6000 {
            return Err("a Discord message's embeds hold at most 6,000 characters in total".into());
        }

        Ok(())
    }
}

impl From<String> for DiscordMessage {
    fn from(content: String) -> Self {
        Self::new(content)
    }
}

impl From<&str> for DiscordMessage {
    fn from(content: &str) -> Self {
        Self::new(content)
    }
}

/// A rich card inside a Discord message.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Embed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<EmbedField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer: Option<EmbedFooter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<EmbedImage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<EmbedImage>,
}

impl Embed {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// The colour of the embed's left border, as `0xRRGGBB`.
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.push(EmbedField::new(name, value));
        self
    }

    pub fn inline_field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.push(EmbedField::new(name, value).inline());
        self
    }

    pub fn footer(mut self, text: impl Into<String>) -> Self {
        self.footer = Some(EmbedFooter { text: text.into() });
        self
    }

    pub fn thumbnail(mut self, url: impl Into<String>) -> Self {
        self.thumbnail = Some(EmbedImage { url: url.into() });
        self
    }

    pub fn image(mut self, url: impl Into<String>) -> Self {
        self.image = Some(EmbedImage { url: url.into() });
        self
    }

    fn validate(&self) -> Result<(), String> {
        at_most(
            "embed title",
            self.title.as_deref().unwrap_or_default(),
            256,
        )?;
        at_most(
            "embed description",
            self.description.as_deref().unwrap_or_default(),
            4096,
        )?;

        if let Some(footer) = &self.footer {
            at_most("embed footer", &footer.text, 2048)?;
        }

        if self.fields.len() > 25 {
            return Err("a Discord embed holds at most 25 fields".into());
        }

        for field in &self.fields {
            at_most("embed field name", &field.name, 256)?;
            at_most("embed field value", &field.value, 1024)?;
        }

        Ok(())
    }

    fn text_length(&self) -> usize {
        let text = [self.title.as_deref(), self.description.as_deref()]
            .into_iter()
            .chain([self.footer.as_ref().map(|footer| footer.text.as_str())])
            .flatten()
            .chain(
                self.fields
                    .iter()
                    .flat_map(|field| [&*field.name, &*field.value]),
            );

        text.map(|part| part.chars().count()).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbedField {
    pub name: String,
    pub value: String,
    #[serde(default)]
    pub inline: bool,
}

impl EmbedField {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            inline: false,
        }
    }

    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbedFooter {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbedImage {
    pub url: String,
}

fn at_most(what: &str, text: &str, limit: usize) -> Result<(), String> {
    if text.chars().count() > limit {
        return Err(format!("a Discord {what} holds at most {limit} characters"));
    }

    Ok(())
}
