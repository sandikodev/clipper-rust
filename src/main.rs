use auto_clipper::{
    analyze_with_gemini, download_video, get_video_duration, get_video_info, process_clips,
    ClipConfig,
};
use dotenv::dotenv;
use std::env;
use tokio::fs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenv().ok();
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <config.json|youtube_url>", args[0]);
        std::process::exit(1);
    }

    let input = &args[1];

    let config: ClipConfig = if input.starts_with("http") {
        println!("🔍 Analyzing YouTube video...");
        let video_info = get_video_info(input).await?;

        println!("📥 Downloading video...");
        let video_file = download_video(input).await?;

        let duration = get_video_duration(&video_file).await?;
        println!("⏱️  Video duration: {:.1}s", duration);

        println!("🤖 Getting AI analysis...");
        let api_key = env::var("GEMINI_API_KEY")?;
        let config = analyze_with_gemini(&video_info, duration, &api_key).await?;

        println!("📝 AI suggested clips:");
        println!("{}", serde_json::to_string_pretty(&config)?);

        config
    } else {
        let config_content = fs::read_to_string(input).await?;
        serde_json::from_str(&config_content)?
    };

    println!(
        "🎬 Processing {} clips from {}",
        config.clips.len(),
        config.input_video
    );

    let results = process_clips(&config).await;
    for (output, success) in results {
        if success {
            println!("✓ Created: {}", output);
        } else {
            eprintln!("✗ Failed: {}", output);
        }
    }

    println!("🎉 Done!");
    Ok(())
}
