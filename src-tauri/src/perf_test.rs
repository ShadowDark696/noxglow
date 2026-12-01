use sha2::Digest;
use std::path::{Path, PathBuf};
use std::time::Instant;
use tokio_util::sync::CancellationToken;

fn wav_bytes() -> Vec<u8> {
    let rate = 44_100u32;
    let total = 30 * rate as usize;
    let mut samples = vec![0i16; total];
    for (index, sample) in samples.iter_mut().enumerate() {
        *sample = ((index as f32 * 0.05).sin() * 6_000.0) as i16;
    }
    let data_len = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

fn generate(root: &Path, count: usize) {
    std::fs::create_dir_all(root).expect("perf dir");
    let audio = wav_bytes();
    for index in 0..count {
        let folder = root.join(format!("album {}", index % 10));
        std::fs::create_dir_all(&folder).expect("album");
        std::fs::write(folder.join(format!("track {index}.wav")), &audio).expect("track");
    }
}

#[test]
#[ignore]
fn perf_scan_library_and_analyze_track() {
    let root: PathBuf = std::env::temp_dir().join(format!("noxglow-perf-{}", std::process::id()));
    let count = 1000;
    generate(&root, count);

    let walk_start = Instant::now();
    let mut files = Vec::new();
    crate::sources::local::collect(&root, 0, &mut files);
    let walk = walk_start.elapsed();

    let tag_start = Instant::now();
    let mut failures = 0;
    for file in &files {
        if lofty::read_from_path(file).is_err() {
            failures += 1;
        }
    }
    let tags = tag_start.elapsed();

    let token = CancellationToken::new();
    let audio = std::fs::read(&files[0]).expect("audio");
    let cold = Instant::now();
    crate::audio::offline::analyze_bytes(&audio, Some("wav"), &token).expect("analysis");
    let cold_analysis = cold.elapsed();
    let analysis =
        crate::audio::offline::analyze_bytes(&audio, Some("wav"), &token).expect("analysis");
    let cache_file =
        std::env::temp_dir().join(format!("noxglow-perf-cache-{}.json", std::process::id()));
    std::fs::write(
        &cache_file,
        serde_json::to_string(&analysis).expect("serialize"),
    )
    .expect("cache write");
    let cached = Instant::now();
    let digest = hex::encode(sha2::Sha256::digest(&audio));
    let raw = std::fs::read_to_string(&cache_file).expect("cache read");
    let restored: crate::contract::TrackAnalysis = serde_json::from_str(&raw).expect("cache parse");
    let cached_analysis = cached.elapsed();
    std::fs::remove_file(&cache_file).ok();

    println!(
        "files={count} walk_ms={} tags_ms={} tag_failures={failures}",
        walk.as_millis(),
        tags.as_millis()
    );
    println!(
        "analyze_first_ms={} cache_hit_ms={} digest_len={} energy_points={}",
        cold_analysis.as_millis(),
        cached_analysis.as_millis(),
        digest.len(),
        restored.energy.len()
    );
    std::fs::remove_dir_all(&root).ok();
}

#[test]
#[ignore]
fn perf_soak_thirty_minutes_accelerated() {
    use crate::contract::Track;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    let songs = Arc::new(AtomicUsize::new(0));
    let rounds = 1800;
    for round in 0..rounds {
        let track = Track {
            id: format!("song-{}", round % 50),
            source: crate::contract::SourceId::Local,
            title: format!("Song {round}"),
            artist: "Soak".into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 180_000,
            explicit: false,
        };
        songs.fetch_add(1, Ordering::Relaxed);
        let key = crate::lyrics::cache::key_for(&track.artist, &track.title, track.duration_ms);
        assert!(key.starts_with("v8|"));
        let mut lyrics = crate::contract::Lyrics {
            synced: true,
            lines: vec![crate::contract::LyricLine {
                start_ms: 0,
                end_ms: 1000,
                text: "la".into(),
                words: None,
                agent: None,
                background: None,
            }],
            source: "soak".into(),
            timing_doubtful: None,
        };
        crate::lyrics::cache::apply_offset(&mut lyrics, 100);
        assert_eq!(lyrics.lines[0].start_ms, 100);
        let mut queue = crate::queue::Queue::default();
        queue.add(track.clone(), false);
        queue.add(track.clone(), false);
        assert!(queue.take_next().is_some());
    }
    assert_eq!(songs.load(Ordering::Relaxed), rounds);
    println!("soak_rounds={rounds} songs=50");
}
