use rustube::VideoFetcher;
use soundcloud::Client;

use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::prelude::*;
use serenity::prelude::*;
use songbird::{SerenityInit, input::ffmpeg};

pub struct MusicHandler;

#[async_trait]
impl EventHandler for MusicHandler {
    async fn message(&self, ctx: Context, msg: Message) {
        // Join voice channel
        if msg.content == "!join" {
            let guild_id = msg.guild_id.unwrap();
            let channel_id = msg
                .author
                .voice_state(&ctx.cache)
                .and_then(|vs| vs.channel_id);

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
            let url = msg.content.trim_start_matches("!play ").to_string();
            let video = VideoFetcher::from_url(&url).unwrap().fetch().await.unwrap();
            let stream_url = video.best_audio().unwrap().url.clone();

            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();

            if let Some(handler_lock) = manager.get(guild_id) {
                let mut handler = handler_lock.lock().await;
                let source = ffmpeg(stream_url).await.unwrap();

                // Add to queue
                handler.enqueue_source(source);
                let _ = msg
                    .channel_id
                    .say(&ctx.http, format!("🎶 Queued: {}", url))
                    .await;

                // If nothing is playing, start immediately
                if handler.queue().current().is_none() {
                    handler.queue().resume();
                }
            } else {
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "Not in a voice channel! Use !join first.")
                    .await;
            }
        }

        // Pause
        if msg.content == "!pause" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let mut handler = handler_lock.lock().await;
                if handler.queue().current().is_some() {
                    handler.queue().pause();
                    let _ = msg.channel_id.say(&ctx.http, "⏸️ Paused playback!").await;
                }
            }
        }

        // Resume
        if msg.content == "!resume" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let mut handler = handler_lock.lock().await;
                if handler.queue().current().is_some() {
                    handler.queue().resume();
                    let _ = msg.channel_id.say(&ctx.http, "▶️ Resumed playback!").await;
                }
            }
        }

        // Skip
        if msg.content == "!skip" {
            let guild_id = msg.guild_id.unwrap();
            let manager = songbird::get(&ctx).await.unwrap().clone();
            if let Some(handler_lock) = manager.get(guild_id) {
                let mut handler = handler_lock.lock().await;
                if handler.queue().current().is_some() {
                    handler.queue().skip();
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
                let queue = handler.queue().current_queue();
                if queue.is_empty() {
                    let _ = msg.channel_id.say(&ctx.http, "📭 Queue is empty!").await;
                } else {
                    let mut response = String::from("📜 Current Queue:\n");
                    for (i, track) in queue.iter().enumerate() {
                        response.push_str(&format!("{}. {:?}\n", i + 1, track.metadata().title));
                    }
                    let _ = msg.channel_id.say(&ctx.http, response).await;
                }
            }
        }
    }
}
