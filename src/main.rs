use reqwest::Client;
use serde::Deserialize;
use std::error::Error;
use std::{env, fs};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    // let url = swap_url("https://x.com/diemubing/status/2136444600168681807".to_string());
    let mut url = match args.len() {
        1 => {
            panic!("No argument was passed");
        }
        2 => args[1].clone(),
        _ => panic!("to many arguments"),
    };
    url = swap_url(url);
    fetch(&url, "twitter-dl", "0.0.1").await?;
    Ok(())
}

fn swap_url(url: String) -> String {
    if url.contains("x.com") {
        url.replace("x.com", "api.fxtwitter.com")
    } else {
        String::from("error")
    }
}

async fn fetch(
    url: &str,
    application_name: &str,
    application_version: &str,
) -> Result<(), Box<dyn Error>> {
    let client = Client::builder()
        .user_agent(format!(
            "User-Agent: {}/{}",
            application_name, application_version
        ))
        .build()?;
    let body: serde_json::Value = client.get(url).send().await?.json().await?;
    // println!("{}", body);
    handle_request(body).await?;
    Ok(())
}

async fn handle_request(reply: serde_json::Value) -> Result<(), Box<dyn Error>> {
    if reply["code"] != 200 {
        panic!(
            "Error wrong no reply 200, returned reply: {}",
            reply["code"]
        );
    }

    // println!("Artist: {}", reply["tweet"]["author"]["screen_name"]);
    download_image(reply).await?;
    Ok(())
}
async fn download_image(json: serde_json::Value) -> Result<Vec<String>, Box<dyn Error>> {
    let author = json["tweet"]["author"]["screen_name"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    let media = parse_media(json)?;
    let mut files: Vec<String> = Vec::new();
    for e in media {
        let mut file = File::create("tmp").await?;
        let mut response = reqwest::get(e.url).await?;
        while let Some(chunk) = response.chunk().await? {
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        let kind = infer::get_from_path("tmp")
            .expect("file read successfully")
            .expect("file type is known");
        let ext = kind.extension();
        let name = format!("{}-{}.{}", author, e.id, ext);
        fs::rename("tmp", &name)?;
        files.push(name);
    }
    Ok(files)
}
#[derive(Debug, Deserialize)]
struct MediaItem {
    id: String,
    url: String,
}

fn parse_media(mut json: serde_json::Value) -> Result<Vec<MediaItem>, Box<dyn Error>> {
    let all = json
        .pointer_mut("/tweet/media/all")
        .ok_or("media not found")?
        .take();
    Ok(serde_json::from_value(all)?)
}

fn edit_metadata(
    json: serde_json::Value,
    file_names: Vec<String>,
    post_url: String,
) -> Result<(), Box<dyn Error>> {
    let artist_name = json["tweet"]["author"]["screen_name"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    let artist_url = json["tweet"]["author"]["url"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    let post_description = json["tweet"]["author"]["description"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    for e in file_names {}
    Ok(())
}
