use serde::{Deserialize, Serialize};
use std::process::Command;
use tokio::fs;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Clip {
    pub start: String,
    pub end: String,
    pub output: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct ClipConfig {
    pub input_video: String,
    pub clips: Vec<Clip>,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Vec<GeminiCandidate>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiContentResponse,
}

#[derive(Deserialize)]
struct GeminiContentResponse {
    parts: Vec<GeminiPartResponse>,
}

#[derive(Deserialize)]
struct GeminiPartResponse {
    text: String,
}

pub async fn get_video_info(url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let output = Command::new("yt-dlp")
        .args(["--get-title", "--get-duration", url])
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub async fn download_video(url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let output = Command::new("yt-dlp")
        .args(["-f", "best[height<=720]", "-o", "video.%(ext)s", url])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "Failed to download: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok("video.mp4".to_string())
}

pub async fn get_video_duration(
    file: &str,
) -> Result<f64, Box<dyn std::error::Error + Send + Sync>> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            file,
        ])
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().parse()?)
}

pub async fn analyze_with_gemini(
    video_info: &str,
    duration: f64,
    api_key: &str,
) -> Result<ClipConfig, Box<dyn std::error::Error + Send + Sync>> {
    let prompt = format!(
        "Analyze this YouTube video and suggest 3-5 viral-worthy clips (10-30 seconds each) \
from a {:.0} second video titled: {}\n\n\
Return ONLY a JSON object in this exact format:\n\
{{\n  \"input_video\": \"video.mp4\",\n  \"clips\": [\n    {{\n      \
\"start\": \"00:00:10\",\n      \"end\": \"00:00:25\",\n      \
\"output\": \"viral_clip_1.mp4\"\n    }}\n  ]\n}}\n\n\
Focus on moments that would be most engaging for social media.",
        duration,
        video_info.trim()
    );

    let json_payload = serde_json::json!({
        "contents": [{ "parts": [{ "text": prompt }] }]
    });

    let temp_file = format!("gemini_request_{}.json", uuid::Uuid::new_v4());
    fs::write(&temp_file, json_payload.to_string()).await?;

    let output = Command::new("curl")
        .args([
            "-s", "-X", "POST",
            "-H", "Content-Type: application/json",
            "-d", &format!("@{}", temp_file),
            &format!(
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
                api_key
            ),
        ])
        .output()?;

    fs::remove_file(&temp_file).await.ok();

    if !output.status.success() {
        return Err(format!(
            "Gemini API error: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    let response_text = String::from_utf8_lossy(&output.stdout);
    let gemini_response: GeminiResponse = serde_json::from_str(&response_text)?;
    let text = &gemini_response.candidates[0].content.parts[0].text;

    let json_start = text.find('{').unwrap_or(0);
    let json_end = text.rfind('}').unwrap_or(text.len()) + 1;
    Ok(serde_json::from_str(&text[json_start..json_end])?)
}

pub async fn process_clips(config: &ClipConfig) -> Vec<(String, bool)> {
    let mut results = vec![];
    for clip in &config.clips {
        let output = Command::new("ffmpeg")
            .args([
                "-i",
                &config.input_video,
                "-ss",
                &clip.start,
                "-to",
                &clip.end,
                "-c",
                "copy",
                "-avoid_negative_ts",
                "make_zero",
                &clip.output,
                "-y",
            ])
            .output();
        let success = output.map(|o| o.status.success()).unwrap_or(false);
        results.push((clip.output.clone(), success));
    }
    results
}
