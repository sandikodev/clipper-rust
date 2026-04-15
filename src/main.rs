use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use std::env;
use std::process::Command;
use tokio::fs;

/// Extracts the first JSON object from a string by finding the outermost `{` and `}`.
/// Returns the substring containing the JSON object, or an empty string if no braces are found.
fn extract_json_object(text: &str) -> &str {
    let start = match text.find('{') {
        Some(i) => i,
        None => return "",
    };
    let end = match text.rfind('}') {
        Some(i) => i + 1,
        None => return "",
    };
    if end <= start {
        return "";
    }
    &text[start..end]
}

#[derive(Deserialize, Serialize, Debug)]
struct Clip {
    start: String,
    end: String,
    output: String,
}

#[derive(Deserialize, Debug)]
struct ClipConfig {
    input_video: String,
    clips: Vec<Clip>,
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

async fn get_video_info(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("yt-dlp")
        .args(["--get-title", "--get-duration", url])
        .output()?;

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

async fn analyze_with_gemini(
    video_info: &str,
    duration: f64,
) -> Result<String, Box<dyn std::error::Error>> {
    dotenv().ok();
    let api_key = env::var("GEMINI_API_KEY")?;

    let prompt = format!(
        "Analyze this YouTube video and suggest 3-5 viral-worthy clips (10-30 seconds each) from a {:.0} second video titled: {}

Return ONLY a JSON object in this exact format:
{{
  \"input_video\": \"video.mp4\",
  \"clips\": [
    {{
      \"start\": \"00:00:10\",
      \"end\": \"00:00:25\",
      \"output\": \"viral_clip_1.mp4\"
    }}
  ]
}}

Focus on moments that would be most engaging for social media.",
        duration, video_info.trim()
    );

    let json_payload = serde_json::json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }]
    });

    let temp_file = format!("gemini_request_{}.json", std::process::id());
    fs::write(&temp_file, json_payload.to_string()).await?;

    let output = Command::new("curl")
        .args([
            "-X", "POST",
            "-H", "Content-Type: application/json",
            "-d", &format!("@{}", temp_file),
            &format!("https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}", api_key)
        ])
        .output()?;

    fs::remove_file(temp_file).await.ok();

    if !output.status.success() {
        return Err(format!(
            "Gemini API error: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    let response_text = String::from_utf8_lossy(&output.stdout);
    let gemini_response: GeminiResponse = serde_json::from_str(&response_text)?;
    Ok(gemini_response.candidates[0].content.parts[0].text.clone())
}

async fn download_video(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("yt-dlp")
        .args(["-f", "best[height<=720]", "-o", "video.%(ext)s", url])
        .output()?;

    if !output.status.success() {
        return Err(format!(
            "Failed to download video: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    Ok("video.mp4".to_string())
}

async fn get_video_duration(file: &str) -> Result<f64, Box<dyn std::error::Error>> {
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

    let duration_str = String::from_utf8_lossy(&output.stdout);
    Ok(duration_str.trim().parse()?)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <config.json|youtube_url>", args[0]);
        std::process::exit(1);
    }

    let input = &args[1];

    let config: ClipConfig = if input.starts_with("http") {
        // YouTube URL mode
        println!("🔍 Analyzing YouTube video...");
        let video_info = get_video_info(input).await?;

        println!("📥 Downloading video...");
        let video_file = download_video(input).await?;

        let duration = get_video_duration(&video_file).await?;
        println!("⏱️  Video duration: {:.1}s", duration);

        println!("🤖 Getting AI analysis...");
        let gemini_response = analyze_with_gemini(&video_info, duration).await?;

        // Extract JSON from response
        let json_str = extract_json_object(&gemini_response);

        println!("📝 AI suggested clips:");
        println!("{}", json_str);

        serde_json::from_str(json_str)?
    } else {
        // Config file mode
        let config_content = fs::read_to_string(input).await?;
        serde_json::from_str(&config_content)?
    };

    println!(
        "🎬 Processing {} clips from {}",
        config.clips.len(),
        config.input_video
    );

    for (i, clip) in config.clips.iter().enumerate() {
        println!("Creating clip {}: {} -> {}", i + 1, clip.start, clip.end);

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
            .output()?;

        if output.status.success() {
            println!("✓ Created: {}", clip.output);
        } else {
            eprintln!(
                "✗ Failed to create {}: {}",
                clip.output,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    println!("🎉 Done!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- extract_json_object tests (pure function, no I/O, no flakiness) ---

    #[test]
    fn test_extract_json_simple_object() {
        let input = r#"{"key": "value"}"#;
        let result = extract_json_object(input);
        assert_eq!(result, r#"{"key": "value"}"#);
    }

    #[test]
    fn test_extract_json_with_surrounding_text() {
        let input =
            r#"Here is the JSON: {"input_video": "video.mp4", "clips": []} and some trailing text"#;
        let result = extract_json_object(input);
        assert_eq!(result, r#"{"input_video": "video.mp4", "clips": []}"#);
    }

    #[test]
    fn test_extract_json_with_markdown_fences() {
        let input = "```json\n{\"clips\": []}\n```";
        let result = extract_json_object(input);
        assert_eq!(result, r#"{"clips": []}"#);
    }

    #[test]
    fn test_extract_json_nested_braces() {
        let input = r#"Response: {"clips": [{"start": "00:00:10", "end": "00:00:20"}]}"#;
        let result = extract_json_object(input);
        let parsed: serde_json::Value = serde_json::from_str(result).unwrap();
        assert!(parsed["clips"].is_array());
    }

    #[test]
    fn test_extract_json_no_braces() {
        let result = extract_json_object("no json here");
        assert_eq!(result, "");
    }

    #[test]
    fn test_extract_json_empty_string() {
        let result = extract_json_object("");
        assert_eq!(result, "");
    }

    #[test]
    fn test_extract_json_only_open_brace() {
        let result = extract_json_object("prefix { but no close");
        assert_eq!(result, "");
    }

    #[test]
    fn test_extract_json_only_close_brace() {
        let result = extract_json_object("no open } suffix");
        assert_eq!(result, "");
    }

    // --- Serde deserialization tests (pure, deterministic) ---

    #[test]
    fn test_clip_config_deserialization() {
        let json = r#"{
            "input_video": "test.mp4",
            "clips": [
                {"start": "00:00:10", "end": "00:00:25", "output": "clip_1.mp4"},
                {"start": "00:01:00", "end": "00:01:15", "output": "clip_2.mp4"}
            ]
        }"#;
        let config: ClipConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.input_video, "test.mp4");
        assert_eq!(config.clips.len(), 2);
        assert_eq!(config.clips[0].start, "00:00:10");
        assert_eq!(config.clips[0].end, "00:00:25");
        assert_eq!(config.clips[0].output, "clip_1.mp4");
        assert_eq!(config.clips[1].start, "00:01:00");
    }

    #[test]
    fn test_clip_config_empty_clips() {
        let json = r#"{"input_video": "test.mp4", "clips": []}"#;
        let config: ClipConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.input_video, "test.mp4");
        assert!(config.clips.is_empty());
    }

    #[test]
    fn test_clip_config_missing_field() {
        let json = r#"{"clips": []}"#;
        let result: Result<ClipConfig, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_clip_serialization_roundtrip() {
        let clip = Clip {
            start: "00:00:05".to_string(),
            end: "00:00:20".to_string(),
            output: "out.mp4".to_string(),
        };
        let json = serde_json::to_string(&clip).unwrap();
        let deserialized: Clip = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.start, "00:00:05");
        assert_eq!(deserialized.end, "00:00:20");
        assert_eq!(deserialized.output, "out.mp4");
    }

    #[test]
    fn test_gemini_response_deserialization() {
        let json = r#"{
            "candidates": [{
                "content": {
                    "parts": [{"text": "some AI response text"}]
                }
            }]
        }"#;
        let response: GeminiResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.candidates.len(), 1);
        assert_eq!(
            response.candidates[0].content.parts[0].text,
            "some AI response text"
        );
    }

    #[test]
    fn test_gemini_response_invalid_json() {
        let json = r#"{"not_candidates": []}"#;
        let result: Result<GeminiResponse, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    // --- Integration: extract + parse pipeline (pure, deterministic) ---

    #[test]
    fn test_extract_and_parse_clip_config() {
        let gemini_output = r#"Here are the suggested clips:
```json
{"input_video": "video.mp4", "clips": [{"start": "00:00:07", "end": "00:00:22", "output": "viral_clip_1.mp4"}]}
```
These clips capture the most engaging moments."#;
        let json_str = extract_json_object(gemini_output);
        let config: ClipConfig = serde_json::from_str(json_str).unwrap();
        assert_eq!(config.input_video, "video.mp4");
        assert_eq!(config.clips.len(), 1);
        assert_eq!(config.clips[0].start, "00:00:07");
    }

    #[test]
    fn test_extract_and_parse_no_json_returns_empty() {
        let text = "The AI returned nothing useful";
        let json_str = extract_json_object(text);
        assert!(json_str.is_empty());
        assert!(serde_json::from_str::<ClipConfig>(json_str).is_err());
    }
}
