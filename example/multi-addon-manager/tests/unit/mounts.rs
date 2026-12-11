use super::*;
use std::fs::File;

#[test]
fn single_and_split_archives_use_the_same_mount_path() {
    let id = NonZeroU64::new(42).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let base = folder.join("42.vpk");

    File::create(folder.join("42_000.vpk")).unwrap();
    assert!(archive_path(folder, id).is_err());

    File::create(folder.join("42_dir.vpk")).unwrap();
    assert_eq!(archive_path(folder, id).unwrap(), base);

    std::fs::remove_file(folder.join("42_dir.vpk")).unwrap();
    File::create(&base).unwrap();
    assert_eq!(archive_path(folder, id).unwrap(), base);
}
