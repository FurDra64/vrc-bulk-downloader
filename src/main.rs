use std::env;
use std::fs;
use regex::Regex;
use rayon::prelude::*;
use reqwest;
use std::io;
use glob::glob;

fn parse_image(s: &str) -> Result<Vec<String>, regex::Error> {
    let re = Regex::new(r"Attempting to load image from URL '([^']+)'")?;

    let urls: Vec<String> = s.par_lines()
        .filter_map(|line| {
            re.captures(line)
                .and_then(|caps| caps.get(1))
                .map(|m| m.as_str().to_string())
        })
        .collect();
    Ok(urls)
}

fn download_image(url: &str, path: &str) {
    println!("Download File: {}", url);

    let clean_url_part = url.split('?').next().unwrap_or(url);

    let mut filename = clean_url_part
        .split('/')
        .last()
        .filter(|s| !s.is_empty())
        .unwrap_or("downloaded_file")
        .to_string();

    let common_extensions = ["jpg", "jpeg", "png", "gif", "webp", "bmp", "tiff", "ico"];
    let has_extension = common_extensions.iter().any(|ext| {
        filename.to_lowercase().ends_with(&format!(".{}", ext))
    });

    if !has_extension {
        filename.push_str(".png");
    }
    
    fs::create_dir_all(path).unwrap();

    let filepath = format!("{}/{}", path, filename);

    let mut response = reqwest::blocking::get(url).unwrap();

    let mut dest = fs::File::create(&filepath).unwrap();
    io::copy(&mut response, &mut dest).unwrap();
}

fn main() {
    let log_dir_pattern: String;
    #[cfg(target_os = "windows")]
    {
        let userprofile = env::var("USERPROFILE")
            .expect("環境変数 USERPROFILE が設定されていません。");
        log_dir_pattern = format!("{}\\AppData\\LocalLow\\VRChat\\VRChat\\output_log_*.txt", userprofile);
    }

    #[cfg(target_os = "linux")]
    {
        let home = env::var("HOME")
            .expect("環境変数 HOME が設定されていません。");
        log_dir_pattern = format!("{}/.steam/steam/steamapps/compatdata/438100/pfx/drive_c/users/steamuser/AppData/LocalLow/VRChat/VRChat/output_log_*.txt", home);
    }

    let paths = glob(&log_dir_pattern)
        .expect("ログファイルのパスの取得に失敗しました。")
        .filter_map(Result::ok)
        .collect::<Vec<_>>();
    for path in paths {
        println!("---{:?}---",&path);
        let content = fs::read_to_string(path).unwrap();

        let url_list = parse_image(&content).unwrap();
        url_list.par_iter().for_each(|url| {
            download_image(url, "downloaded_images");
        });
    }
}