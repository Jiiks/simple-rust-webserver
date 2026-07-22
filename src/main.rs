use axum::Router;
use clap::Parser;
use std::{fs, path::Path};
use tower_http::services::ServeDir;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, default_value = "3000")]
    port: u16,
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    #[arg(long, default_value = "public")]
    path: String,
    #[arg(long, default_value = "public")]
    serve: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let serve_route = args.serve.trim_start_matches('/');
    let clean_path = args.path.trim_start_matches('/');

    println!(
        "Serving {}:{}/{clean_path} - {serve_route}",
        args.host, args.port
    );
    println!("Use --port, --host, --serve, --path to change");

    let serve_dir = Path::new(clean_path);
    if serve_dir.exists() && !serve_dir.is_dir() {
        return Err(format!("{} is not a directory", serve_dir.display()).into());
    }
    fs::create_dir_all(serve_dir)?;

    let app = Router::new().nest_service(&format!("/{serve_route}"), ServeDir::new(serve_dir));

    let addr = format!("{}:{}", args.host, args.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
