use little_exif::exif_tag::ExifTag;
use little_exif::metadata::Metadata;
use serde::Deserialize;
use std::error::Error;
use std::path::Path;
use std::{env, fs};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    // let url = swap_url("https://x.com/diemubing/status/2136444600168681807".to_string());
    let url = match args.len() {
        1 => {
            panic!("No argument was passed");
        }
        2 => panic!("Missing url"),
        3 => args[2].clone(),
        _ => panic!("to many arguments"),
    };
    let target_folder = args[1].clone();
    let new_url = swap_url(&url);
    println!("{}", url);
    let json = fetch_json(&new_url, "twitter-dl", "0.0.1").await?;
    handle_request(json, url, target_folder).await?;
    Ok(())
}

fn swap_url(url: &str) -> String {
    if url.contains("x.com") {
        url.replace("x.com", "api.fxtwitter.com")
    } else {
        String::from("error")
    }
}

async fn fetch_json(
    url: &str,
    application_name: &str,
    application_version: &str,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let certs = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|der| reqwest::Certificate::from_der(der))
        .collect::<Result<Vec<_>, _>>()?;
    let client = reqwest::Client::builder()
        .tls_certs_only(certs)
        .user_agent(format!(
            "User-Agent: {}/{}",
            application_name, application_version
        ))
        .build()?;
    let body: serde_json::Value = client.get(url).send().await?.json().await?;
    // println!("{}", body);
    Ok(body)
}

async fn handle_request(
    reply: serde_json::Value,
    original_url: String,
    target_folder: String,
) -> Result<(), Box<dyn Error>> {
    if reply["code"] != 200 {
        panic!(
            "Error wrong no reply 200, returned reply: {}",
            reply["code"]
        );
    }

    // println!("Artist: {}", reply["tweet"]["author"]["screen_name"]);
    let images = download_image(reply.clone(), target_folder).await?;
    edit_metadata(reply, images, original_url)?;
    Ok(())
}
async fn download_image(
    json: serde_json::Value,
    target_folder: String,
) -> Result<Vec<String>, Box<dyn Error>> {
    let author = json["tweet"]["author"]["screen_name"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    let media = parse_media(json)?;
    let mut files: Vec<String> = Vec::new();
    let certs = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|der| reqwest::Certificate::from_der(der))
        .collect::<Result<Vec<_>, _>>()?;
    let client = reqwest::Client::builder().tls_certs_only(certs).build()?;
    for e in media {
        let mut file = File::create("tmp").await?;
        let mut response = client.get(e.url).send().await?;
        while let Some(chunk) = response.chunk().await? {
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        let kind = infer::get_from_path("tmp")
            .expect("file read successfully")
            .expect("file type is known");
        let ext = kind.extension();
        let name = format!("{}/{}-{}.{}", target_folder, author, e.id, ext);
        fs::copy("tmp", &name)?;
        fs::remove_file("tmp")?;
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
    let artist_name = ExifTag::Artist(
        json["tweet"]["author"]["screen_name"]
            .as_str()
            .ok_or("Username not found")?
            .to_owned(),
    );
    let artist_url = json["tweet"]["author"]["url"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    let post_description = json["tweet"]["author"]["description"]
        .as_str()
        .ok_or("Username not found")?
        .to_owned();
    let description = ExifTag::ImageDescription(format!("{} | {}", post_description, post_url));
    let mut metadata = Metadata::new();
    metadata.set_tag(artist_name);
    metadata.set_tag(description);
    for elements in file_names {
        metadata.write_to_file(Path::new(&elements))?;
    }
    Ok(())
}
