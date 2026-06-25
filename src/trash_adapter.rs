use std::path::Path;

use anyhow::{Context, Result};

pub trait Trash {
    fn trash(&self, path: &Path) -> Result<()>;
}

#[derive(Debug, Default)]
pub struct SystemTrash;

impl Trash for SystemTrash {
    fn trash(&self, path: &Path) -> Result<()> {
        trash_crate::delete(path)
            .with_context(|| format!("failed to move '{}' to trash", path.display()))
    }
}
