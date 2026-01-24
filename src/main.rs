use serde::{Deserialize, Serialize};
use std::process::Command;
use tokio::fs;
use dotenv::dotenv;
use std::env;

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

async fn analyze_with_gemini(video_info: &str, duration: f64) -> Result<String, Box<dyn std::error::Error>> {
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

    let temp_file = "gemini_request.json";
    fs::write(temp_file, json_payload.to_string()).await?;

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
        return Err(format!("Gemini API error: {}", String::from_utf8_lossy(&output.stderr)).into());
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
        return Err(format!("Failed to download video: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    Ok("video.mp4".to_string())
}

async fn get_video_duration(file: &str) -> Result<f64, Box<dyn std::error::Error>> {
    let output = Command::new("ffprobe")
        .args(["-v", "quiet", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", file])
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
        let json_start = gemini_response.find('{').unwrap_or(0);
        let json_end = gemini_response.rfind('}').unwrap_or(gemini_response.len()) + 1;
        let json_str = &gemini_response[json_start..json_end];
        
        println!("📝 AI suggested clips:");
        println!("{}", json_str);
        
        serde_json::from_str(json_str)?
    } else {
        // Config file mode
        let config_content = fs::read_to_string(input).await?;
        serde_json::from_str(&config_content)?
    };

    println!("🎬 Processing {} clips from {}", config.clips.len(), config.input_video);

    for (i, clip) in config.clips.iter().enumerate() {
        println!("Creating clip {}: {} -> {}", i + 1, clip.start, clip.end);
        
        let output = Command::new("ffmpeg")
            .args([
                "-i", &config.input_video,
                "-ss", &clip.start,
                "-to", &clip.end,
                "-c", "copy",
                "-avoid_negative_ts", "make_zero",
                &clip.output,
                "-y"
            ])
            .output()?;

        if output.status.success() {
            println!("✓ Created: {}", clip.output);
        } else {
            eprintln!("✗ Failed to create {}: {}", clip.output, String::from_utf8_lossy(&output.stderr));
        }
    }

    println!("🎉 Done!");
    Ok(())
}
