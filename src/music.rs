use rustube::Video;

use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::prelude::*;

use songbird::input::Input;
use std::ops::Deref;

pub struct MusicHandler;

#[async_trait]
impl EventHandler for MusicHandler {
    async fn message(&self, ctx: Context, msg: Message) {
        // Join voice channel
        if msg.content == "!join" {
            let guild_id = msg.guild_id.unwrap();
            
            // Get the user's voice channel
            let channel_id = guild_id
                .to_guild_cached(&ctx)
                .and_then(|guild| {
                    guild.voice_states.get(&msg.author.id)
                        .and_then(|voice_state| voice_state.channel_id)
                });

            if let Some(channel) = channel_id {
                let manager = songbird::get(&ctx).await.unwrap().clone();
                let _ = manager.join(guild_id, channel).await;
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "🎤 Joined voice channel!")
                    .await;
            } else {
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "You must be in a voice channel!")
                    .await;
            }
        }

        // Leave voice channel
        if msg.content == "!leave" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Err(_) = manager.remove(guild_id).await {
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "❌ Not in a voice channel!")
                    .await;
            } else {
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "👋 Left the voice channel!")
                    .await;
            }
        }

        // Play music (queue support)
        if msg.content.starts_with("!play ") {
            let url_str = msg.content.trim_start_matches("!play ").to_string();
            
            // Validate URL
            match url::Url::parse(&url_str) {
                Ok(url) => {
                    match Video::from_url(&url).await {
                        Ok(video) => {
                            // Get the best audio stream
                            if let Some(stream) = video.best_audio() {
                                let stream_url = stream.signature_cipher.url.clone();
                                let guild_id = msg.guild_id.unwrap();
                                let manager = songbird::get(&ctx).await.unwrap().clone();

                                if let Some(handler_lock) = manager.get(guild_id) {
                                    let mut handler = handler_lock.lock().await;
                                    
                                    let source = Input::from(stream_url.to_string());
                                    handler.driver.enqueue_input(source);
                                    let _ = msg
                                        .channel_id
                                        .say(&ctx.http, format!("🎶 Queued: {}", url_str))
                                        .await;
                                } else {
                                    let _ = msg
                                        .channel_id
                                        .say(&ctx.http, "Not in a voice channel! Use !join first.")
                                        .await;
                                }
                            } else {
                                let _ = msg
                                    .channel_id
                                    .say(&ctx.http, "❌ No audio stream found in video!")
                                    .await;
                            }
                        },
                        Err(e) => {
                            let _ = msg
                                .channel_id
                                .say(&ctx.http, format!("❌ Failed to fetch video: {}", e))
                                .await;
                        }
                    }
                },
                Err(_) => {
                    let _ = msg
                        .channel_id
                        .say(&ctx.http, "❌ Invalid URL format!")
                        .await;
                }
            }
        }

        // Pause
        if msg.content == "!pause" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let handler = handler_lock.lock().await;
                let queue = handler.driver.queue();
                if queue.is_empty() {
                    let _ = msg.channel_id.say(&ctx.http, "❌ Queue is empty!").await;
                } else {
                    queue.pause();
                    let _ = msg.channel_id.say(&ctx.http, "⏸️ Paused playback!").await;
                }
            }
        }

        // Resume
        if msg.content == "!resume" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let handler = handler_lock.lock().await;
                let queue = handler.driver.queue();
                if queue.is_empty() {
                    let _ = msg.channel_id.say(&ctx.http, "❌ Queue is empty!").await;
                } else {
                    queue.resume();
                    let _ = msg.channel_id.say(&ctx.http, "▶️ Resumed playback!").await;
                }
            }
        }

        // Skip
        if msg.content == "!skip" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let handler = handler_lock.lock().await;
                let queue = handler.driver.queue();
                if queue.is_empty() {
                    let _ = msg.channel_id.say(&ctx.http, "❌ Nothing to skip!").await;
                } else {
                    queue.skip();
                    let _ = msg.channel_id.say(&ctx.http, "⏭️ Skipped track!").await;
                }
            }
        }

        // Show queue
        if msg.content == "!queue" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let handler = handler_lock.lock().await;
                let queue = handler.driver.queue();
                if queue.is_empty() {
                    let _ = msg.channel_id.say(&ctx.http, "📭 Queue is empty!").await;
                } else {
                    let mut response = String::from("📜 Current Queue:\n");
                    for (i, track) in queue.current_queue().iter().enumerate() {
                        let title = track.metadata().title.as_ref()
                            .cloned()
                            .unwrap_or_else(|| "Unknown Track".to_string());
                        response.push_str(&format!("{}. {}\n", i + 1, title));
                    }
                    let _ = msg.channel_id.say(&ctx.http, response).await;
                }
            }
        }
    }
}
