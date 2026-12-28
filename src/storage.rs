use std::path::PathBuf;

pub(crate) fn data_dir() -> PathBuf {
    dirs::data_dir()
        .expect("cannot resolve the Bulk Renamer data directory")
        .join("daggas/bulk-renamer")
}
