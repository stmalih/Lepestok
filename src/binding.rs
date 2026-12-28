use std::hash::{DefaultHasher, Hash, Hasher};
pub fn key(path: &str) -> u64 {
    let mut h = DefaultHasher::new();
    path.to_lowercase().hash(&mut h);
    h.finish()
}
pub fn index() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("LepestokData")
        .join("attached.txt")
}
