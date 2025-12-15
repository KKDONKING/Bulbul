# Songbird 0.5.0 and Rustube 0.6 API Examples

## SONGBIRD 0.5.0 API

### 1. Getting the Handler/Call from Songbird Manager

```rust
use songbird::Songbird;
use serenity::client::Context;
use serenity::model::id::GuildId;

// Get the Songbird manager from context
let manager = songbird::get(ctx)
    .await
    .expect("Songbird Voice client placed in at initialisation.")
    .clone();

// Get the Call handler for a specific guild
if let Some(handler_lock) = manager.get(guild_id) {
    // handler_lock is Arc<Mutex<Call>>
    let mut handler = handler_lock.lock().await;
    
    // Now you have access to the Call handler
    // ...
}
```

### 2. Enqueuing Audio Sources

```rust
use songbird::input::{YoutubeDl, Input};

// Method 1: Using YoutubeDl (lazy source, restartable)
let source = YoutubeDl::new(http_client, url);
let handle = handler.enqueue_input(source.into()).await;

// Method 2: Using a File source
use songbird::input::File;
let file = File::new("path/to/audio.wav");
let handle = handler.enqueue_input(file.into()).await;

// Method 3: Using a raw Input
let input: Input = /* ... */;
let handle = handler.enqueue_input(input).await;

// Method 4: Enqueuing a Track with additional configuration
use songbird::tracks::Track;
let mut track = Track::new(/* input */);
// Add event handlers, configure track...
let handle = handler.enqueue(track).await;

// Method 5: Get queue length after enqueuing
let queue_len = handler.queue().len();
println!("Position in queue: {}", queue_len);
```

### 3. Queue Control Methods

```rust
// Access the queue
let queue = handler.queue();

// PAUSE: Pause the currently playing track
queue.pause()?;

// RESUME/PLAY: Resume the currently playing track
queue.resume()?;

// SKIP: Skip to the next track in the queue
queue.skip()?;

// STOP: Stop all playback and clear the queue
queue.stop();

// Current track
if let Some(current) = queue.current() {
    // current is TrackHandle
    // You can control this specific track
}

// Queue length
let len = queue.len();
println!("Tracks in queue: {}", len);

// Check if queue is empty
if queue.is_empty() {
    println!("Queue is empty!");
}
```

### 4. Individual Track Control (TrackHandle)

```rust
// From enqueue_input or enqueue
let track_handle = handler.enqueue_input(source).await;

// PLAY a track (resume if paused)
track_handle.play()?;

// PAUSE a track
track_handle.pause()?;

// STOP a track (final, triggers TrackEvent::End)
track_handle.stop()?;

// SET VOLUME (0.0 - 2.0, where 1.0 is normal)
track_handle.set_volume(0.5)?;

// SEEK to a position (on supported formats)
use songbird::tracks::SeekRequest;
track_handle.seek(SeekRequest::Position(Duration::from_secs(10)))?;

// GET TRACK INFO
let info = track_handle.get_info().await?;
println!("Playing: {:?}", info.playing);
println!("Volume: {}", info.volume);
```

### 5. Getting Queue Information

```rust
let queue = handler.queue();

// Queue length
let total = queue.len();

// Iterate over queue and modify
queue.modify_queue(|deque| {
    for (idx, queued) in deque.iter().enumerate() {
        println!("Track {}: {:?}", idx, queued);
    }
});

// Get currently playing track
if let Some(current) = queue.current() {
    if let Ok(info) = current.get_info().await {
        println!("Now Playing: {:?}", info);
    }
}

// Check if empty
if queue.is_empty() {
    println!("No tracks queued");
}
```

### 6. Playing Input Sources

```rust
// Direct play method (plays immediately)
let source = YoutubeDl::new(http_client, url);
let input: Input = source.into();

// play_input plays immediately
let handle = handler.play_input(input);

// enqueue_input adds to queue
let handle = handler.enqueue_input(input).await;
```

---

## RUSTUBE 0.6 API

### 1. Fetch a Video and Get Streams

```rust
use rustube::Video;
use url::Url;

// Method 1: From URL
let url = Url::parse("https://www.youtube.com/watch?v=VIDEO_ID")?;
let video = Video::from_url(&url).await?;

// Method 2: From ID
use rustube::Id;
let id = Id::from_raw("VIDEO_ID")?;
let video = Video::from_id(id.into_owned()).await?;
```

### 2. Get Video Information

```rust
// Get basic info
let title = video.title();
println!("Title: {}", title);

let video_details = video.video_details();
println!("Video ID: {:?}", video.id());

let age_restricted = video.is_age_restricted();

// Get video_info with metadata
let video_info = video.video_info();
// Contains view_count, is_unplugged_corpus, etc.
```

### 3. Get All Streams

```rust
// Get all available streams
let streams = video.streams();
println!("Available streams: {}", streams.len());

// Access stream properties
for stream in streams.iter() {
    println!("Quality: {:?}", stream.quality);
    println!("Has video: {}", stream.includes_video_track);
    println!("Has audio: {}", stream.includes_audio_track);
    println!("MIME type: {}", stream.mime);
    println!("Bitrate: {:?}", stream.bitrate);
    println!("Audio quality: {:?}", stream.audio_quality);
    println!("Audio sample rate: {:?}", stream.audio_sample_rate);
}
```

### 4. Get Best Audio Stream

```rust
// Method 1: Convenience method (gets best audio-only stream)
if let Some(best_audio) = video.best_audio() {
    println!("Best audio bitrate: {:?}", best_audio.bitrate);
    println!("Audio channels: {:?}", best_audio.audio_channels);
}

// Method 2: Manual filtering for best audio
let best_audio = video.streams()
    .iter()
    .filter(|stream| stream.includes_audio_track && !stream.includes_video_track)
    .max_by_key(|stream| stream.bitrate.unwrap_or(0));

if let Some(stream) = best_audio {
    println!("Best audio stream found!");
}

// Method 3: Get audio with specific quality
let audio = video.streams()
    .iter()
    .filter(|stream| {
        stream.includes_audio_track && 
        !stream.includes_video_track &&
        stream.audio_sample_rate == Some(48000)
    })
    .next();
```

### 5. Extract Stream URL

```rust
// Stream contains the signature_cipher with the URL
if let Some(stream) = video.best_audio() {
    // Get the URL from the SignatureCipher
    let url = &stream.signature_cipher.url;
    println!("Stream URL: {}", url);
    
    // You can now use this URL directly
    // Example: stream to Discord via a web request client
}

// For more control, access signature_cipher directly
if let Some(stream) = video.streams().first() {
    let cipher = &stream.signature_cipher;
    // cipher.url contains the actual stream URL
    // This URL can be used to fetch the audio stream
}
```

### 6. Download or Stream Audio

```rust
// Method 1: Download best audio
if let Some(stream) = video.best_audio() {
    let path = stream.download().await?;
    println!("Downloaded to: {:?}", path);
}

// Method 2: Download to specific directory
if let Some(stream) = video.best_audio() {
    let path = stream.download_to_dir("/tmp").await?;
    println!("Downloaded to: {:?}", path);
}

// Method 3: Download to specific file path
if let Some(stream) = video.best_audio() {
    stream.download_to("/tmp/audio.mp4").await?;
}

// Method 4: Get content length before downloading
if let Some(stream) = video.best_audio() {
    let content_length = stream.content_length().await?;
    println!("File size: {} bytes", content_length);
    
    // Then download
    let path = stream.download().await?;
}

// Method 5: Access URL without downloading (for streaming)
if let Some(stream) = video.best_audio() {
    let url = &stream.signature_cipher.url;
    // Use url with a streaming client like reqwest
    // to stream audio directly to Discord
}
```

### 7. Filter Streams by Properties

```rust
// Get best quality with both video and audio
let best_quality = video.streams()
    .iter()
    .filter(|stream| stream.includes_video_track && stream.includes_audio_track)
    .max_by_key(|stream| stream.quality_label);

// Get only audio streams with specific codec
let opus_audio = video.streams()
    .iter()
    .filter(|stream| {
        stream.includes_audio_track &&
        !stream.includes_video_track &&
        stream.codecs.iter().any(|c| c.contains("opus"))
    })
    .next();

// Get by format type
use rustube::video_info::player_response::streaming_data::FormatType;
let adaptive = video.streams()
    .iter()
    .filter(|stream| stream.format_type == Some(FormatType::Adaptive))
    .next();

// Get by quality
use rustube::video_info::player_response::streaming_data::Quality;
let hd_streams = video.streams()
    .iter()
    .filter(|stream| matches!(stream.quality, Quality::High))
    .collect::<Vec<_>>();
```

---

## Integration Example: Discord Bot with Songbird & Rustube

```rust
use rustube::Video;
use songbird::input::YoutubeDl;
use url::Url;

async fn play_youtube_video(
    handler: &mut songbird::Call,
    youtube_url: &str,
) -> Result<()> {
    // Fetch video info using rustube
    let url = Url::parse(youtube_url)?;
    let video = Video::from_url(&url).await?;
    
    // Get audio stream info
    if let Some(audio_stream) = video.best_audio() {
        println!("Playing: {} ({}s)", 
            video.title(),
            audio_stream.approx_duration_ms.unwrap_or(0) / 1000
        );
    }
    
    // Enqueue with songbird
    let source = YoutubeDl::new(reqwest::Client::new(), youtube_url);
    let handle = handler.enqueue_input(source.into()).await;
    
    // Control playback
    handle.play()?;
    
    // Get queue info
    println!("Queue length: {}", handler.queue().len());
    
    Ok(())
}
```

---

## Key Method Names Reference

### Songbird Call/Handler Methods
- `enqueue_input(input: Input) -> TrackHandle`
- `enqueue(track: Track) -> TrackHandle`
- `play_input(input: Input) -> TrackHandle`
- `queue() -> &TrackQueue`

### TrackQueue Methods
- `pause() -> TrackResult<()>`
- `resume() -> TrackResult<()>`
- `skip() -> TrackResult<()>`
- `stop()`
- `len() -> usize`
- `is_empty() -> bool`
- `current() -> Option<TrackHandle>`
- `modify_queue<F>(func: F) -> O`

### TrackHandle Methods
- `play() -> TrackResult<()>`
- `pause() -> TrackResult<()>`
- `stop() -> TrackResult<()>`
- `set_volume(volume: f32) -> TrackResult<()>`
- `seek(pos: SeekRequest) -> TrackResult<()>`
- `get_info() -> impl Future<Output = TrackResult<TrackState>>`

### Rustube Video Methods
- `Video::from_url(url: &Url) -> Result<Self>`
- `Video::from_id(id: IdBuf) -> Result<Self>`
- `video.title() -> &str`
- `video.video_info() -> &VideoInfo`
- `video.streams() -> &Vec<Stream>`
- `video.best_audio() -> Option<&Stream>`
- `video.best_quality() -> Option<&Stream>`
- `video.is_age_restricted() -> bool`

### Stream Methods
- `stream.download() -> Result<PathBuf>`
- `stream.download_to_dir(dir: P) -> Result<PathBuf>`
- `stream.download_to(path: P) -> Result<()>`
- `stream.content_length() -> Result<u64>`
- `stream.signature_cipher.url` (access stream URL directly)

### Stream Properties
- `includes_audio_track: bool`
- `includes_video_track: bool`
- `quality: Quality`
- `quality_label: Option<QualityLabel>`
- `bitrate: Option<u64>`
- `audio_channels: Option<u8>`
- `audio_sample_rate: Option<u64>`
- `audio_quality: Option<AudioQuality>`
- `mime: Mime`
- `codecs: Vec<String>`
