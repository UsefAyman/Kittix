pub const VIDEO: &[&str] = &[
    "mp4", "m4v", "mkv", "avi", "mov", "wmv", "webm", "mpeg", "mpg", "ts", "m2ts", "flv", "ogv",
    "mts", "vob", "3gp",
];
pub const AUDIO: &[&str] = &[
    "mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "aif", "aiff", "mka", "oga", "ac3",
    "alac",
];
pub fn supported(ext: &str) -> bool {
    VIDEO.contains(&ext) || AUDIO.contains(&ext)
}
