use std::{fs, path::Path};

use serde_json::{Map, Value};

use crate::error::Result;

pub type Flags = Map<String, Value>;

pub fn read(path: &Path) -> Result<Flags> {
    match fs::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => Ok(serde_json::from_str(&text)?),
        Ok(_) => Ok(Flags::new()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Flags::new()),
        Err(e) => Err(e.into()),
    }
}

pub fn write(path: &Path, flags: &Flags) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(flags)?)?;
    Ok(())
}
