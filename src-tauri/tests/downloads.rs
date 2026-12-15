//! Download flows end to end, offline:
//!  * TikTok goes through a local stand-in for the watermark-free API
//!    (`FILLERNCUT_TIKTOK_API_HOST`), serving a video, a photo post and an error.
//!  * Instagram / X / TikTok-fallback go through a fake `yt-dlp` shell script
//!    placed where the app keeps its managed copy.

mod common;

use common::*;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Listener;

// ───────────────────────── local TikTok API stand-in ─────────────────────────

const VIDEO_ID: &str = "1111111111111111111";
const PHOTO_ID: &str = "2222222222222222222";
const SINGLE_ID: &str = "4444444444444444444";
const ERROR_ID: &str = "3333333333333333333";

// Tweets on the local stand-in for Twitter's embed endpoint.
const TWEET_ONE: &str = "5000000000000000001";
const TWEET_THREE: &str = "5000000000000000003";
const TWEET_VIDEO: &str = "5000000000000000004";
const TWEET_GONE: &str = "5000000000000000005";
const TWEET_HANGUP: &str = "5000000000000000006";

struct Fixture {
    _dir: tempfile::TempDir,
    host: String,
}

fn fixture() -> &'static Fixture {
    static F: OnceLock<Fixture> = OnceLock::new();
    F.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        let video = std::fs::read(make_video(dir.path(), "post.mp4", "720x1280", 2)).unwrap();
        let imgs: Vec<Vec<u8>> = ["red", "green", "blue"]
            .iter()
            .enumerate()
            .map(|(i, c)| std::fs::read(make_png(dir.path(), &format!("p{i}.png"), "540x720", c)).unwrap())
            .collect();
        let music_path = dir.path().join("music.aac");
        ff(&[
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=330:duration=2",
            "-c:a",
            "aac",
            "-f",
            "adts",
            music_path.to_str().unwrap(),
        ]);
        let music = std::fs::read(music_path).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let host = format!("http://{}", listener.local_addr().unwrap());
        let base = host.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (video, imgs, music, base) = (video.clone(), imgs.clone(), music.clone(), base.clone());
                std::thread::spawn(move || serve(stream, &video, &imgs, &music, &base));
            }
        });
        std::env::set_var("FILLERNCUT_TIKTOK_API_HOST", &host);
        std::env::set_var("FILLERNCUT_TWITTER_SYNDICATION_HOST", &host);
        std::env::set_var("FILLERNCUT_TWITTER_IMAGE_HOST", &host);
        std::env::set_var("FILLERNCUT_INSTAGRAM_HOST", &host);
        Fixture { _dir: dir, host }
    })
}

fn serve(mut s: std::net::TcpStream, video: &[u8], imgs: &[Vec<u8>], music: &[u8], base: &str) {
    let mut buf = [0u8; 4096];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]);
    let target = req.split_whitespace().nth(1).unwrap_or("/").to_string();
    let photo = |n: usize| json!({ "type": "photo", "media_url_https": format!("https://pbs.twimg.com/media/img{n}.jpg") });
    let tweet = |id: &str, media: Vec<Value>| json!({ "__typename": "Tweet", "id_str": id, "text": "hi", "mediaDetails": media });
    // Instagram share links: one redirects to the reel, one is a page naming the post, one
    // leads nowhere.
    if target.starts_with("/share/reel/BAredirect") {
        let _ = write!(
            s,
            "HTTP/1.1 302 Found\r\nLocation: /reel/C1a2B3c4D5e/?igsh=shared\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        return;
    }
    let (status, ctype, body): (&str, &str, Vec<u8>) = if target.starts_with("/share/BApage") {
        let page = r#"<html><head><link rel="canonical" href="https://www.instagram.com/p/DfTzKxmt1yk/"></head></html>"#;
        ("200 OK", "text/html", page.as_bytes().to_vec())
    } else if target.starts_with("/share/") {
        ("200 OK", "text/html", b"<html>Instagram</html>".to_vec())
    } else if target.starts_with("/tweet-result") {
        // Like the real endpoint: without a token it answers `{}`.
        let has_token = target
            .split("token=")
            .nth(1)
            .is_some_and(|t| !t.is_empty() && !t.starts_with('&'));
        let json = if !has_token {
            json!({})
        } else if target.contains(&format!("id={TWEET_ONE}")) {
            tweet(TWEET_ONE, vec![photo(0)])
        } else if target.contains(&format!("id={TWEET_THREE}")) {
            tweet(TWEET_THREE, vec![photo(0), photo(1), photo(2)])
        } else if target.contains(&format!("id={TWEET_VIDEO}")) {
            tweet(
                TWEET_VIDEO,
                vec![
                    json!({ "type": "video", "media_url_https": "https://pbs.twimg.com/ext_tw_video_thumb/1/pu/img/x.jpg" }),
                ],
            )
        } else if target.contains(&format!("id={TWEET_HANGUP}")) {
            return;
        } else {
            json!({})
        };
        ("200 OK", "application/json", json.to_string().into_bytes())
    } else if let Some(i) = target
        .strip_prefix("/media/img")
        .and_then(|r| r.split_once(".jpg?"))
        .filter(|(_, query)| query.contains("name=orig"))
        .and_then(|(n, _)| n.parse::<usize>().ok())
    {
        // Only the original size is served, so a picture fetched without `?name=orig` fails.
        ("200 OK", "image/png", imgs[i].clone())
    } else if target.starts_with("/api/") {
        let json = if target.contains(VIDEO_ID) {
            json!({"code":0,"data":{"id":VIDEO_ID,"title":"A video","hdplay":format!("{base}/video.mp4"),"play":format!("{base}/video.mp4")}})
        } else if target.contains(SINGLE_ID) {
            json!({"code":0,"data":{"id":SINGLE_ID,"title":"One photo",
                "images":[format!("{base}/img0.png")],
                "music":format!("{base}/music.aac")}})
        } else if target.contains(PHOTO_ID) {
            json!({"code":0,"data":{"id":PHOTO_ID,"title":"Photos",
                "images":[format!("{base}/img0.png"),format!("{base}/img1.png"),format!("{base}/img2.png")],
                "music":format!("{base}/music.aac")}})
        } else {
            json!({"code":-1,"msg":"Url parsing is failed! Please check url."})
        };
        ("200 OK", "application/json", json.to_string().into_bytes())
    } else if target == "/video.mp4" {
        ("200 OK", "video/mp4", video.to_vec())
    } else if let Some(i) = target
        .strip_prefix("/img")
        .and_then(|r| r.strip_suffix(".png"))
        .and_then(|r| r.parse::<usize>().ok())
    {
        ("200 OK", "image/png", imgs[i].clone())
    } else if target == "/music.aac" {
        ("200 OK", "audio/aac", music.to_vec())
    } else {
        ("404 Not Found", "text/plain", b"nope".to_vec())
    };
    let _ = write!(
        s,
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = s.write_all(&body);
}

// ───────────────────────── fake yt-dlp ─────────────────────────

const FAKE_YTDLP: &str = r#"#!/usr/bin/env bash
here="$(cd "$(dirname "$0")" && pwd)"
[ "$1" = "--version" ] && { echo 2026.01.01; exit 0; }
for a in "$@"; do
  if [ "$a" = "--dump-single-json" ]; then
    # The "what is in this post?" lookup, kept apart from the download call.
    printf '%s\n' "$@" > "$here/info-args.txt"
    # --write-pages: the answers Instagram gave, saved in the current folder.
    echo '<html>logged-out web page</html>' > "./IG_p_C1.dump"
    [ -f "$here/music.json" ] && cp "$here/music.json" "./IG_api_v1_media_1_info_.dump"
    [ -f "$here/info.json" ] && { cat "$here/info.json"; exit 0; }
    echo "ERROR: nothing known about this post" >&2; exit 1
  fi
done
printf '%s\n' "$@" > "$here/args.txt"
printf '%s\n' "$@" "----" >> "$here/calls.txt"
# Instagram's logged-in API refusing the request: only when the browser login is used.
if [ -f "$here/fail-with-cookies.txt" ] && printf '%s\n' "$@" | grep -qx -- "--cookies-from-browser"; then
  cat "$here/fail-with-cookies.txt" >&2; exit 1
fi
# yt-dlp reports whether the video is live before it decides to download it.
if [ -f "$here/live.txt" ]; then echo "FCLIVE|is_live"; exit 0; fi
echo "FCLIVE|not_live"
[ -f "$here/slow.txt" ] && exec sleep 30
if [ -f "$here/fail.txt" ]; then cat "$here/fail.txt" >&2; exit 1; fi
while [ $# -gt 0 ]; do
  if [ "$1" = "-o" ]; then template="$2"; fi
  shift
done
out="$(dirname "$template")/fake-download.mp4"
cp "$(cat "$here/sample_path.txt")" "$out"
echo "FCPROG|50|100|NA|1000"
echo "FCPROG|100|100|NA|1000"
if [ -f "$here/two-streams.txt" ]; then
  # Video first, then the sound starts over from 0%.
  echo "FCPROG|0|40|NA|1000"
  echo "FCPROG|20|40|NA|1000"
  echo "FCPROG|40|40|NA|1000"
fi
echo "FCFILE|$out"
"#;

fn install_fake_ytdlp(h: &Harness) -> PathBuf {
    let sample = make_video(h.dir.path(), "from-ytdlp.mp4", "320x240", 1);
    let bin_dir = h.dir.path().join("data/bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    let script = bin_dir.join("yt-dlp");
    std::fs::write(&script, FAKE_YTDLP).unwrap();
    std::fs::write(bin_dir.join("sample_path.txt"), sample).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin_dir
}

/// Downloads are temporary and live in the cache folder.
fn set_download_dir(h: &Harness) -> PathBuf {
    h.dir.path().join("cache").join("downloads")
}

fn collect_progress(h: &Harness) -> Arc<Mutex<Vec<f64>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    h.app.listen("job-progress", move |ev| {
        let p: Value = serde_json::from_str(ev.payload()).unwrap();
        if p["job"] == "download" {
            if let Some(f) = p["fraction"].as_f64() {
                s2.lock().unwrap().push(f);
            }
        }
    });
    seen
}

/// `<dir>/YYYY-MM-DD_HH-MM-SS.mp4` (optionally `-2`, `-3`… if taken).
fn assert_timestamp_named(path: &str, dir: &Path) {
    let p = Path::new(path);
    assert_eq!(p.parent().unwrap(), dir);
    let name = p.file_name().unwrap().to_string_lossy().into_owned();
    let b = name.as_bytes();
    let pattern = b"dddd-dd-dd_dd-dd-dd";
    assert!(b.len() >= 23 && b.ends_with(b".mp4"), "{name}");
    for (i, k) in pattern.iter().enumerate() {
        match k {
            b'd' => assert!(b[i].is_ascii_digit(), "{name}"),
            other => assert_eq!(b[i], *other, "{name}"),
        }
    }
}

fn dims(path: &str) -> (u64, u64, f64) {
    probe_dims(path)
}

// ───────────────────────── tests ─────────────────────────

#[test]
fn tiktok_video_downloads_without_watermark_via_the_api() {
    let Some(h) = harness() else { return };
    fixture();
    let dir = set_download_dir(&h);
    let progress = collect_progress(&h);

    // The bare 19-digit post id is accepted, as the UI promises.
    let res = call(&h.win, "download_link", json!({ "url": VIDEO_ID })).unwrap();
    let path = res["path"].as_str().unwrap();
    assert_eq!(res["platform"], "tiktok");
    assert_eq!(res["title"], "A video");
    assert_timestamp_named(path, &dir);
    assert_eq!(dims(path).0, 720);

    let p = progress.lock().unwrap().clone();
    assert!(
        !p.is_empty() && p.iter().all(|f| (0.0..=1.0).contains(f)),
        "{p:?}"
    );
    assert!(p.contains(&1.0), "the download reports completion: {p:?}");
}

#[test]
fn tiktok_photo_post_becomes_a_portrait_slideshow_with_sound() {
    let Some(h) = harness() else { return };
    fixture();
    let dir = set_download_dir(&h);
    let progress = collect_progress(&h);

    let url = format!("https://www.tiktok.com/@someone/photo/{PHOTO_ID}");
    let res = call(&h.win, "download_link", json!({ "url": url })).unwrap();
    let path = res["path"].as_str().unwrap();
    assert_timestamp_named(path, &dir);

    let (w, hgt, dur) = dims(path);
    assert_eq!((w, hgt), (1080, 1920));
    assert!((dur - 9.0).abs() < 0.3, "3 photos x 3 s, got {dur}");
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["hasAudio"], true, "the post's sound is kept");

    // Progress only ever moves forward and the scratch folder is cleaned up.
    let p = progress.lock().unwrap().clone();
    assert!(
        p.windows(2).all(|w| w[1] >= w[0] - 1e-9),
        "progress went backwards: {p:?}"
    );
    assert!(!h.dir.path().join(format!("cache/slideshow-{PHOTO_ID}")).exists());
    assert!(std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .all(|e| !e.file_name().to_string_lossy().contains("partial")));
}

#[test]
fn one_photo_with_music_becomes_a_video_as_long_as_the_music() {
    let Some(h) = harness() else { return };
    fixture();
    let dir = set_download_dir(&h);

    let url = format!("https://www.tiktok.com/@someone/photo/{SINGLE_ID}");
    let res = call(&h.win, "download_link", json!({ "url": url })).unwrap();
    let path = res["path"].as_str().unwrap();
    assert_timestamp_named(path, &dir);
    assert!(path.ends_with(".mp4"), "it stays a video file");

    // The fixture's music is 2 s long (not the usual 3 s per photo).
    let (w, hgt, dur) = dims(path);
    assert_eq!((w, hgt), (1080, 1920));
    assert!((dur - 2.0).abs() < 0.3, "follows the music, got {dur}");
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["isImage"], false);
    assert_eq!(probe["hasAudio"], true);
}

#[test]
fn tiktok_api_failure_falls_back_to_ytdlp() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);

    let res = call(&h.win, "download_link", json!({ "url": ERROR_ID })).unwrap();
    assert!(res["path"].as_str().unwrap().ends_with("fake-download.mp4"));
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert!(
        args.contains(&format!("https://www.tiktok.com/@_/video/{ERROR_ID}")),
        "{args}"
    );
}

#[test]
fn instagram_goes_through_ytdlp_with_the_selected_browser_cookies() {
    let Some(h) = harness() else { return };
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    let mut s = call(&h.win, "get_settings", json!({})).unwrap();
    s["cookiesBrowser"] = json!("chrome");
    call(&h.win, "save_settings", json!({ "settings": s })).unwrap();
    let progress = collect_progress(&h);

    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/C1a2B3c4D5e/?igsh=zzz" }),
    )
    .unwrap();
    assert_eq!(res["platform"], "instagram");
    assert!(Path::new(res["path"].as_str().unwrap()).starts_with(&dir));

    let args: Vec<String> = std::fs::read_to_string(bin.join("args.txt"))
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let i = args
        .iter()
        .position(|a| a == "--cookies-from-browser")
        .expect("cookies flag");
    assert_eq!(args[i + 1], "chrome");
    assert_eq!(
        args.last().unwrap(),
        "https://www.instagram.com/reel/C1a2B3c4D5e/",
        "tracking params stripped, URL last"
    );
    assert_eq!(args[args.len() - 2], "--");

    let p = progress.lock().unwrap().clone();
    assert!(
        p.contains(&0.5) && p.contains(&1.0),
        "yt-dlp progress is forwarded: {p:?}"
    );
}

// ───────────────────────── Instagram posts made of pictures ─────────────────────────

/// What yt-dlp prints for a photo post: no formats, the pictures smallest first.
fn photo_post_info(host: &str, count: usize) -> String {
    let slide = |i: usize| {
        json!({ "formats": [], "duration": null, "thumbnails": [
            { "id": "0", "url": format!("{host}/small-{i}.png") },
            { "id": "1", "url": format!("{host}/img{i}.png") },
        ]})
    };
    if count == 1 {
        slide(0).to_string()
    } else {
        json!({ "_type": "playlist", "entries": (0..count).map(slide).collect::<Vec<_>>() }).to_string()
    }
}

#[test]
fn instagram_photo_post_is_downloaded_as_a_photo_to_edit() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    let mut s = call(&h.win, "get_settings", json!({})).unwrap();
    s["cookiesBrowser"] = json!("chrome");
    call(&h.win, "save_settings", json!({ "settings": s })).unwrap();
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [Instagram] C1a2: There is no video in this post\n",
    )
    .unwrap();
    std::fs::write(bin.join("info.json"), photo_post_info(&host, 1)).unwrap();

    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/?img_index=1" }),
    )
    .unwrap();
    assert_eq!(res["platform"], "instagram");
    let path = res["path"].as_str().unwrap();
    assert_eq!(Path::new(path).parent().unwrap(), dir);
    assert!(path.ends_with(".jpg"), "{path}");
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["isImage"], true, "it opens in the photo editor");
    assert_eq!(
        (probe["width"].as_u64(), probe["height"].as_u64()),
        (Some(540), Some(720)),
        "the biggest picture, not the small one"
    );

    // The lookup used the same login and the cleaned-up link, and never downloaded.
    let info: Vec<String> = std::fs::read_to_string(bin.join("info-args.txt"))
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let i = info.iter().position(|a| a == "--cookies-from-browser").unwrap();
    assert_eq!(info[i + 1], "chrome");
    assert!(info.contains(&"--no-download".to_string()));
    assert_eq!(info.last().unwrap(), "https://www.instagram.com/p/C1a2B3c4D5e/");
}

/// What Instagram's logged-in answer looks like for a photo post with music.
fn music_answer(url: &str, consumption: Value) -> String {
    json!({ "items": [{ "media_type": 1, "music_metadata": { "music_info": {
        "music_asset_info": { "title": "Song", "progressive_download_url": url },
        "music_consumption_info": consumption,
    }}}]})
    .to_string()
}

fn instagram_photo_post(bin: &Path, photos: usize, music: Option<String>) {
    let host = &fixture().host;
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [Instagram] C1a2: There is no video in this post\n",
    )
    .unwrap();
    std::fs::write(bin.join("info.json"), photo_post_info(host, photos)).unwrap();
    if let Some(answer) = music {
        std::fs::write(bin.join("music.json"), answer).unwrap();
    }
}

fn no_scratch_left(h: &Harness) {
    let cache = h.dir.path().join("cache");
    assert!(
        std::fs::read_dir(&cache).unwrap().flatten().all(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            !n.starts_with("instagram-") && !n.starts_with("slideshow-")
        }),
        "scratch folders are cleaned up"
    );
}

#[test]
fn instagram_photo_with_music_becomes_a_video_of_the_picture_and_the_music() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    let mut s = call(&h.win, "get_settings", json!({})).unwrap();
    s["cookiesBrowser"] = json!("chrome");
    call(&h.win, "save_settings", json!({ "settings": s })).unwrap();
    // The post plays 1 s of the track, starting half a second in.
    let answer = music_answer(
        &format!("{host}/music.aac"),
        json!({ "audio_asset_start_time_in_ms": 500, "overlap_duration_in_ms": 1000 }),
    );
    instagram_photo_post(&bin, 1, Some(answer));

    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/" }),
    )
    .unwrap();
    let path = res["path"].as_str().unwrap();
    assert_timestamp_named(path, &dir);
    assert!(res["note"].is_null(), "nothing to apologise for: {res}");
    let (w, hgt, dur) = dims(path);
    assert_eq!((w, hgt), (1080, 1920));
    assert!(
        (dur - 1.0).abs() < 0.3,
        "as long as the stretch the post plays, got {dur}"
    );
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["hasAudio"], true);
    assert_eq!(probe["isImage"], false);
    no_scratch_left(&h);
}

#[test]
fn without_a_stated_stretch_the_whole_track_is_used() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    // A start past the end of the 2 s track is nonsense: fall back to all of it.
    for consumption in [
        json!({}),
        json!({ "audio_asset_start_time_in_ms": 90000, "overlap_duration_in_ms": 5000 }),
    ] {
        let answer = music_answer(&format!("{host}/music.aac"), consumption);
        instagram_photo_post(&bin, 1, Some(answer));
        let res = call(
            &h.win,
            "download_link",
            json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/" }),
        )
        .unwrap();
        let (_, _, dur) = dims(res["path"].as_str().unwrap());
        assert!((dur - 2.0).abs() < 0.4, "got {dur}");
    }
}

#[test]
fn instagram_carousel_with_music_keeps_three_seconds_per_photo() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    instagram_photo_post(
        &bin,
        3,
        Some(music_answer(&format!("{host}/music.aac"), json!({}))),
    );
    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/" }),
    )
    .unwrap();
    let path = res["path"].as_str().unwrap();
    let (_, _, dur) = dims(path);
    assert!((dur - 9.0).abs() < 0.3, "got {dur}");
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["hasAudio"], true);
    no_scratch_left(&h);
}

#[test]
fn a_single_photo_whose_music_cannot_be_fetched_is_still_a_photo() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    let mut s = call(&h.win, "get_settings", json!({})).unwrap();
    s["cookiesBrowser"] = json!("chrome");
    call(&h.win, "save_settings", json!({ "settings": s })).unwrap();
    instagram_photo_post(
        &bin,
        1,
        Some(music_answer(&format!("{host}/gone.aac"), json!({}))),
    );
    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/" }),
    )
    .unwrap();
    let path = res["path"].as_str().unwrap();
    assert!(
        path.ends_with(".jpg") && Path::new(path).starts_with(&dir),
        "{path}"
    );
    assert!(res["note"].as_str().unwrap().contains("music"), "{res}");
    no_scratch_left(&h);
}

#[test]
fn without_a_login_the_user_is_told_how_to_get_the_music() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    // No browser chosen and the answer Instagram gives anonymously has no music.
    instagram_photo_post(&bin, 1, None);
    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/" }),
    )
    .unwrap();
    assert!(res["path"].as_str().unwrap().ends_with(".jpg"));
    let note = res["note"].as_str().unwrap();
    assert!(note.contains("Settings") && note.contains("music"), "{note}");
    let info = std::fs::read_to_string(bin.join("info-args.txt")).unwrap();
    assert!(info.contains("--write-pages"), "{info}");
    no_scratch_left(&h);
}

#[test]
fn instagram_carousel_of_photos_becomes_a_portrait_slideshow() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    // A carousel is reported differently from a single photo.
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [Instagram] C9: No video formats found!\n",
    )
    .unwrap();
    std::fs::write(bin.join("info.json"), photo_post_info(&host, 3)).unwrap();

    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C9a2B3c4D5e/" }),
    )
    .unwrap();
    let path = res["path"].as_str().unwrap();
    assert_timestamp_named(path, &dir);
    let (w, hgt, dur) = dims(path);
    assert_eq!((w, hgt), (1080, 1920));
    assert!((dur - 9.0).abs() < 0.3, "3 photos x 3 s, got {dur}");
    assert!(
        std::fs::read_dir(h.dir.path().join("cache"))
            .unwrap()
            .flatten()
            .all(|e| !e.file_name().to_string_lossy().starts_with("slideshow-")),
        "scratch folder is cleaned up"
    );
}

#[test]
fn an_instagram_video_that_fails_is_never_turned_into_a_cover_picture() {
    let Some(h) = harness() else { return };
    let host = fixture().host.clone();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [Instagram] R1: There is no video in this post\n",
    )
    .unwrap();
    // The lookup says it has a length, so it's a reel and not a photo.
    let reel =
        json!({ "formats": [], "duration": 12.0, "thumbnails": [{ "url": format!("{host}/img0.png") }] });
    std::fs::write(bin.join("info.json"), reel.to_string()).unwrap();

    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/R1a2B3c4D5e/" }),
    )
    .unwrap_err();
    assert_eq!(err.as_str().unwrap(), "That post doesn't contain a video.");
}

#[test]
fn when_the_picture_lookup_fails_the_original_explanation_is_shown() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [Instagram] C1: There is no video in this post\n",
    )
    .unwrap();
    // No info.json: the fake downloader fails the second look as well.
    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/p/C1a2B3c4D5e/" }),
    )
    .unwrap_err();
    assert_eq!(err.as_str().unwrap(), "That post doesn't contain a video.");
}

// ───────────────────────── X/Twitter posts made of pictures ─────────────────────────

fn tweet_url(id: &str) -> String {
    format!("https://x.com/someone/status/{id}")
}

fn tweet_without_video(bin: &Path) {
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [twitter] 5000000000000000001: No video could be found in this tweet\n",
    )
    .unwrap();
}

#[test]
fn a_tweet_with_one_picture_is_downloaded_as_a_photo_to_edit() {
    let Some(h) = harness() else { return };
    fixture();
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    tweet_without_video(&bin);

    let res = call(&h.win, "download_link", json!({ "url": tweet_url(TWEET_ONE) })).unwrap();
    assert_eq!(res["platform"], "twitter");
    let path = res["path"].as_str().unwrap();
    assert_eq!(Path::new(path).parent().unwrap(), dir);
    assert!(path.ends_with(".jpg"), "{path}");
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["isImage"], true, "it opens in the photo editor");
    // Only `?name=orig` is served, so getting a picture at all means the original size was asked for.
    assert_eq!(
        (probe["width"].as_u64(), probe["height"].as_u64()),
        (Some(540), Some(720))
    );
    assert!(res["note"].is_null());
}

#[test]
fn a_tweet_with_several_pictures_becomes_a_portrait_slideshow() {
    let Some(h) = harness() else { return };
    fixture();
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    tweet_without_video(&bin);

    let res = call(&h.win, "download_link", json!({ "url": tweet_url(TWEET_THREE) })).unwrap();
    let path = res["path"].as_str().unwrap();
    assert_timestamp_named(path, &dir);
    let (w, hgt, dur) = dims(path);
    assert_eq!((w, hgt), (1080, 1920));
    assert!((dur - 9.0).abs() < 0.3, "3 photos x 3 s, got {dur}");
    let probe = call(&h.win, "probe_media", json!({ "path": path })).unwrap();
    assert_eq!(probe["hasAudio"], false);
    assert!(
        std::fs::read_dir(h.dir.path().join("cache"))
            .unwrap()
            .flatten()
            .all(|e| !e.file_name().to_string_lossy().starts_with("slideshow-")),
        "scratch folder is cleaned up"
    );
}

#[test]
fn a_tweet_with_a_video_or_one_that_is_gone_keeps_the_original_explanation() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    tweet_without_video(&bin);
    // A video yt-dlp couldn't get must not turn into its cover picture; a deleted or hidden tweet
    // has no pictures to give.
    for id in [TWEET_VIDEO, TWEET_GONE] {
        let err = call(&h.win, "download_link", json!({ "url": tweet_url(id) })).unwrap_err();
        assert_eq!(
            err.as_str().unwrap(),
            "That post doesn't contain a video.",
            "{id}"
        );
    }
}

#[test]
fn trouble_reaching_the_picture_lookup_is_explained() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    tweet_without_video(&bin);
    let err = call(&h.win, "download_link", json!({ "url": tweet_url(TWEET_HANGUP) })).unwrap_err();
    assert!(err.as_str().unwrap().contains("internet connection"), "{err}");
}

#[test]
fn other_x_errors_never_go_looking_for_pictures() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [twitter] 5000000000000000001: NSFW tweet requires authentication\n",
    )
    .unwrap();
    let err = call(&h.win, "download_link", json!({ "url": tweet_url(TWEET_ONE) })).unwrap_err();
    assert!(err.as_str().unwrap().contains("Settings"), "{err}");
}

// ───────────────────────── YouTube ─────────────────────────

const YOUTUBE: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";

#[test]
fn youtube_links_of_every_kind_go_to_ytdlp_as_one_clean_watch_link() {
    let Some(h) = harness() else { return };
    let dir = set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    for input in [
        "https://youtu.be/dQw4w9WgXcQ?si=tracking&t=30",
        "https://www.youtube.com/shorts/dQw4w9WgXcQ",
        "https://m.youtube.com/watch?v=dQw4w9WgXcQ&list=PLabc123&index=2",
        "look at this https://music.youtube.com/watch?v=dQw4w9WgXcQ lol",
    ] {
        let res = call(&h.win, "download_link", json!({ "url": input })).unwrap();
        assert_eq!(res["platform"], "youtube", "{input}");
        assert!(Path::new(res["path"].as_str().unwrap()).starts_with(&dir));
        let args: Vec<String> = std::fs::read_to_string(bin.join("args.txt"))
            .unwrap()
            .lines()
            .map(String::from)
            .collect();
        assert_eq!(args.last().unwrap(), YOUTUBE, "{input}");
        assert_eq!(args[args.len() - 2], "--");
        assert!(args.contains(&"--no-playlist".to_string()));
        // Video and sound are merged into one mp4, never more than 1080p.
        let f = args.iter().position(|a| a == "-f").unwrap();
        assert!(args[f + 1].contains("height<=?1080"), "{}", args[f + 1]);
        assert!(args.contains(&"--merge-output-format".to_string()));
    }
}

#[test]
fn a_live_stream_that_is_still_going_is_refused_not_downloaded_forever() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(bin.join("live.txt"), "").unwrap();
    let err = call(&h.win, "download_link", json!({ "url": YOUTUBE })).unwrap_err();
    assert!(err.as_str().unwrap().contains("live stream"), "{err}");
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert!(args.contains("!is_live"), "{args}");
    // The slot is free again.
    std::fs::remove_file(bin.join("live.txt")).unwrap();
    assert!(call(&h.win, "download_link", json!({ "url": YOUTUBE })).is_ok());
}

#[test]
fn progress_does_not_jump_back_when_the_sound_starts_downloading() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(bin.join("two-streams.txt"), "").unwrap();
    let progress = collect_progress(&h);
    call(&h.win, "download_link", json!({ "url": YOUTUBE })).unwrap();
    let p = progress.lock().unwrap().clone();
    assert!(p.contains(&0.5) && p.contains(&1.0), "{p:?}");
    assert!(
        p.windows(2).all(|w| w[1] >= w[0] - 1e-9),
        "progress went backwards: {p:?}"
    );
}

#[test]
fn youtube_errors_are_explained_with_what_to_do() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    for (stderr, wanted) in [
        ("ERROR: [youtube] dQw4w9WgXcQ: Sign in to confirm you\u{2019}re not a bot. Use --cookies-from-browser or --cookies", "Settings"),
        ("ERROR: [youtube] dQw4w9WgXcQ: Video unavailable. This video is not available", "unavailable"),
        ("ERROR: [youtube] dQw4w9WgXcQ: Premieres in 3 hours", "hasn't started"),
    ] {
        std::fs::write(bin.join("fail.txt"), format!("{stderr}\n")).unwrap();
        let err = call(&h.win, "download_link", json!({ "url": YOUTUBE })).unwrap_err();
        let msg = err.as_str().unwrap();
        assert!(msg.contains(wanted), "{stderr} -> {msg}");
        assert!(!msg.contains("[youtube]"), "the technical prefix is gone: {msg}");
    }
}

#[test]
fn youtube_links_without_a_single_video_are_refused_before_any_work() {
    let Some(h) = harness() else { return };
    let bin = install_fake_ytdlp(&h);
    for bad in [
        "https://www.youtube.com/playlist?list=PLabc123",
        "https://www.youtube.com/@someone",
        "https://www.youtube.com/watch?v=short",
    ] {
        let err = call(&h.win, "download_link", json!({ "url": bad })).unwrap_err();
        assert!(err.as_str().unwrap().contains("single video"), "{bad}: {err}");
    }
    assert!(!bin.join("args.txt").exists(), "yt-dlp was never started");
}

#[test]
fn twitter_links_are_normalised_for_ytdlp() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://twitter.com/jack/status/20?s=20" }),
    )
    .unwrap();
    assert_eq!(res["platform"], "twitter");
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert!(
        args.trim_end().ends_with("https://x.com/jack/status/20"),
        "{args}"
    );
}

#[test]
fn login_errors_are_explained_with_a_pointer_to_settings() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(
        bin.join("fail.txt"),
        "ERROR: [Instagram] C1a2: Login required. Use --cookies-from-browser\n",
    )
    .unwrap();

    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/C1a2B3c4D5e/" }),
    )
    .unwrap_err();
    let msg = err.as_str().unwrap();
    assert!(msg.contains("Settings") && msg.contains("Instagram"), "{msg}");
}

#[test]
fn unsupported_and_empty_links_are_rejected_before_any_work() {
    let Some(h) = harness() else { return };
    for bad in [
        "",
        "hello",
        "https://vimeo.com/76979871",
        "https://x.com/jack",
        "https://www.youtube.com/playlist?list=PLabc123",
    ] {
        let err = call(&h.win, "download_link", json!({ "url": bad })).unwrap_err();
        assert!(!err.as_str().unwrap().is_empty(), "{bad:?}");
    }
}

#[test]
fn cancelling_a_download_kills_the_downloader_and_frees_the_slot() {
    let Some(h) = harness() else { return };
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(bin.join("slow.txt"), "").unwrap();

    let win = h.win.clone();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop2 = stop.clone();
    let t = std::thread::spawn(move || {
        while !stop2.load(std::sync::atomic::Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let _ = call(&win, "cancel_job", json!({ "job": "download" }));
        }
    });
    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://x.com/jack/status/20" }),
    )
    .unwrap_err();
    assert_eq!(err, json!("Cancelled"));
    // Stop the canceller *before* the next download, or it would cancel that too.
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    t.join().unwrap();

    // Slot is free again: a normal download now succeeds.
    std::fs::remove_file(bin.join("slow.txt")).unwrap();
    let ok = call(
        &h.win,
        "download_link",
        json!({ "url": "https://x.com/jack/status/20" }),
    )
    .unwrap();
    assert!(ok["path"].as_str().unwrap().ends_with("fake-download.mp4"));
}

#[test]
fn fixture_host_is_local() {
    assert!(fixture().host.starts_with("http://127.0.0.1:"));
}

#[test]
fn a_broken_downloader_left_by_an_old_version_is_replaced() {
    let Some(h) = harness() else { return };
    let bin = h.dir.path().join("data/bin");
    std::fs::create_dir_all(&bin).unwrap();
    // What 0.1.0 left behind: present and executable, but crashes on start.
    let broken = bin.join("yt-dlp");
    std::fs::write(
        &broken,
        "#!/usr/bin/env bash\necho 'Failed to load Python shared library' >&2\nexit 1\n",
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&broken, std::fs::Permissions::from_mode(0o755)).unwrap();

    // Reinstalling needs the real network, so just check the broken copy is
    // detected and removed (the download itself may or may not succeed here).
    let _ = call(&h.win, "ytdlp_version", json!({}));
    let content = std::fs::read_to_string(&broken).unwrap_or_default();
    assert!(
        !content.contains("Failed to load Python"),
        "the broken copy must not be kept"
    );
}

#[test]
fn downloads_are_temporary_and_only_discarded_from_the_download_folder() {
    let Some(h) = harness() else { return };
    let dir = set_download_dir(&h);
    install_fake_ytdlp(&h);
    let first = call(
        &h.win,
        "download_link",
        json!({ "url": "https://x.com/jack/status/20" }),
    )
    .unwrap();
    let path = first["path"].as_str().unwrap().to_string();
    // The fake downloader chooses its own name; what matters is the folder.
    assert!(Path::new(&path).starts_with(&dir), "{path}");

    // A video from the user's own disk is never deleted...
    let own = make_video(h.dir.path(), "mine.mp4", "64x64", 1);
    assert_eq!(
        call(&h.win, "discard_download", json!({ "path": own })).unwrap(),
        json!(false)
    );
    assert!(Path::new(&own).is_file());
    // ...but the temporary download is.
    assert_eq!(
        call(&h.win, "discard_download", json!({ "path": path })).unwrap(),
        json!(true)
    );
    assert!(!Path::new(&path).exists());

    // Exports still go to their own, permanent folder.
    let finished = call(&h.win, "export_dir", json!({})).unwrap();
    assert!(finished.as_str().unwrap().ends_with("Finished"), "{finished}");
}

#[test]
fn downloads_are_not_kept_in_the_history() {
    let Some(h) = harness() else { return };
    fixture();
    let url = format!("https://www.tiktok.com/@someone/photo/{PHOTO_ID}");
    call(&h.win, "download_link", json!({ "url": url })).unwrap();
    let list = call(&h.win, "history_list", json!({})).unwrap();
    assert!(list.as_array().unwrap().is_empty(), "{list}");
}

#[test]
fn instagram_share_links_are_followed_to_the_post_before_downloading() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);

    // Redirected to the reel.
    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/share/reel/BAredirect1/" }),
    )
    .unwrap();
    assert_eq!(res["platform"], "instagram");
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert_eq!(
        args.lines().last().unwrap(),
        "https://www.instagram.com/reel/C1a2B3c4D5e/"
    );
    assert!(
        !args.contains("/share/"),
        "yt-dlp never sees the share link: {args}"
    );

    // A page that names the post.
    call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/share/BApage22" }),
    )
    .unwrap();
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert_eq!(
        args.lines().last().unwrap(),
        "https://www.instagram.com/p/DfTzKxmt1yk/"
    );

    // Nowhere: explained, and yt-dlp isn't started.
    std::fs::remove_file(bin.join("args.txt")).unwrap();
    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/share/BAnothing/" }),
    )
    .unwrap_err();
    assert!(err.as_str().unwrap().contains("Copy link"), "{err}");
    assert!(!bin.join("args.txt").exists());
}

#[test]
fn instagram_refusing_the_browser_login_is_retried_without_it() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    let mut s = call(&h.win, "get_settings", json!({})).unwrap();
    s["cookiesBrowser"] = json!("chrome");
    call(&h.win, "save_settings", json!({ "settings": s })).unwrap();
    std::fs::write(
        bin.join("fail-with-cookies.txt"),
        "ERROR: [Instagram] DgR-F1ulS-q: Video info extraction failed: HTTP Error 400: Bad Request (caused by <HTTPError 400: Bad Request>)\n",
    )
    .unwrap();

    let res = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/DgR-F1ulS-q/" }),
    )
    .unwrap();
    assert!(res["path"].as_str().unwrap().ends_with("fake-download.mp4"));
    let calls = std::fs::read_to_string(bin.join("calls.txt")).unwrap();
    let runs: Vec<&str> = calls.split("----").filter(|c| !c.trim().is_empty()).collect();
    assert_eq!(runs.len(), 2, "{calls}");
    assert!(runs[0].contains("--cookies-from-browser"));
    assert!(
        !runs[1].contains("--cookies-from-browser"),
        "the second try has no login"
    );

    // When it fails both ways, the message says what to do.
    std::fs::copy(bin.join("fail-with-cookies.txt"), bin.join("fail.txt")).unwrap();
    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/DgR-F1ulS-q/" }),
    )
    .unwrap_err();
    assert!(err.as_str().unwrap().contains("HTTP 400"), "{err}");

    // Other platforms, and other Instagram errors, aren't retried.
    std::fs::remove_file(bin.join("fail.txt")).unwrap();
    std::fs::remove_file(bin.join("calls.txt")).unwrap();
    std::fs::write(
        bin.join("fail-with-cookies.txt"),
        "ERROR: [Instagram] x: Login required\n",
    )
    .unwrap();
    assert!(call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/DgR-F1ulS-q/" })
    )
    .is_err());
    let calls = std::fs::read_to_string(bin.join("calls.txt")).unwrap();
    assert_eq!(calls.matches("----").count(), 1, "{calls}");
}

#[test]
fn every_download_is_written_to_the_log_with_what_the_downloader_said() {
    let Some(h) = harness() else { return };
    fixture();
    set_download_dir(&h);
    let bin = install_fake_ytdlp(&h);
    std::fs::write(
        bin.join("fail.txt"),
        "[debug] yt-dlp version 2026.12.12\nERROR: [Instagram] DgR-F1ulS-q: Video info extraction failed: HTTP Error 400: Bad Request\n",
    )
    .unwrap();

    let err = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/reel/DgR-F1ulS-q/?igsh=abc" }),
    )
    .unwrap_err();
    // The [debug] line is only in the log, never in what the person is told.
    assert!(!err.as_str().unwrap().contains("[debug]"), "{err}");
    let bad = call(
        &h.win,
        "download_link",
        json!({ "url": "https://www.instagram.com/someone/" }),
    )
    .unwrap_err();

    let log = call(&h.win, "log_read", json!({})).unwrap();
    let text = log["text"].as_str().unwrap();
    for expected in [
        "[download] Link: https://www.instagram.com/reel/DgR-F1ulS-q/?igsh=abc",
        "Read as: Instagram { url: \"https://www.instagram.com/reel/DgR-F1ulS-q/\" }",
        "--verbose",
        "yt-dlp finished",
        "    [debug] yt-dlp version 2026.12.12",
        "Video info extraction failed: HTTP Error 400",
        &format!("Failed: {}", err.as_str().unwrap()),
        "[download] Link: https://www.instagram.com/someone/",
        &format!("Failed: {}", bad.as_str().unwrap()),
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
    assert!(log["path"].as_str().unwrap().ends_with("fillerncut.log"));

    // The page can add what it showed, and the log can be emptied.
    call(
        &h.win,
        "log_note",
        json!({ "area": "shown", "message": "Some error toast" }),
    )
    .unwrap();
    assert!(call(&h.win, "log_read", json!({})).unwrap()["text"]
        .as_str()
        .unwrap()
        .contains("[shown] Some error toast"));
    call(&h.win, "log_clear", json!({})).unwrap();
    let after = call(&h.win, "log_read", json!({})).unwrap();
    assert!(!after["text"].as_str().unwrap().contains("Link:"));
    assert!(after["text"].as_str().unwrap().contains("Log cleared"));
}
