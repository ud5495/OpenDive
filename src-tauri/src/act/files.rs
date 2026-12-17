//! Local file operations executed after the safety gate approves them.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileOp {
    Move,
    Copy,
    Delete,
    Rename,
}

fn require_dst(op: FileOp, dst: Option<&Path>) -> Result<&Path, String> {
    dst.ok_or_else(|| format!("{op:?} requires a destination path"))
}

/// Perform a file operation. Callers must run `safety::gate` first: delete,
/// move, rename and overwrite are confirmation-gated under normal safety.
pub fn execute(op: FileOp, src: &Path, dst: Option<&Path>) -> Result<(), String> {
    match op {
        FileOp::Copy => {
            let dst = require_dst(op, dst)?;
            std::fs::copy(src, dst)
                .map(|_| ())
                .map_err(|e| format!("copy {} -> {} failed: {e}", src.display(), dst.display()))
        }
        FileOp::Move | FileOp::Rename => {
            let dst = require_dst(op, dst)?;
            if std::fs::rename(src, dst).is_ok() {
                return Ok(());
            }
            // Cross-device move fallback: copy then remove the source.
            std::fs::copy(src, dst)
                .map_err(|e| format!("move {} -> {} failed: {e}", src.display(), dst.display()))?;
            std::fs::remove_file(src)
                .map_err(|e| format!("moved {} but could not remove source: {e}", src.display()))
        }
        FileOp::Delete => if src.is_dir() {
            std::fs::remove_dir_all(src)
        } else {
            std::fs::remove_file(src)
        }
        .map_err(|e| format!("delete {} failed: {e}", src.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("opendive-files-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn copy_rename_move_delete() {
        let dir = temp_dir("ops");
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        let c = dir.join("c.txt");
        std::fs::write(&a, "hello").unwrap();

        execute(FileOp::Copy, &a, Some(&b)).unwrap();
        assert!(a.exists() && b.exists());
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "hello");

        execute(FileOp::Rename, &b, Some(&c)).unwrap();
        assert!(!b.exists() && c.exists());

        execute(FileOp::Move, &c, Some(&b)).unwrap();
        assert!(!c.exists() && b.exists());

        execute(FileOp::Delete, &b, None).unwrap();
        assert!(!b.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_destination_is_an_error() {
        let dir = temp_dir("nofile");
        let a = dir.join("a.txt");
        std::fs::write(&a, "x").unwrap();
        assert!(execute(FileOp::Copy, &a, None).is_err());
        assert!(execute(FileOp::Delete, &dir.join("missing"), None).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
