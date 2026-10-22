use std::path::{Component, Path, PathBuf};

pub(crate) fn relative(path: &str) -> &Path {
    let value = Path::new(path);
    assert!(
        !path.is_empty() && !path.contains(['\\', ':', '\0']) && value.components().all(|part| matches!(part, Component::Normal(_))),
        "expected a relative path without parent components: {path}"
    );
    value
}

pub(crate) fn directory(kind: &str) -> PathBuf {
    Path::new(&crate::engine::get_game_directory())
        .join("addons/source2rust")
        .join(kind)
}
