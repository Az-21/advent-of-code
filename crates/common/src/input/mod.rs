//! Workspace-aware puzzle input loading utilities.

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use crate::error::InputError;
use crate::puzzle_id::PuzzleId;

/// Walks upward from `start_dir` and returns the nearest directory containing a workspace `Cargo.toml`.
#[must_use]
pub fn find_workspace_root(start_dir: &Path) -> Option<PathBuf> {
    for ancestor in start_dir.ancestors() {
        let manifest = ancestor.join("Cargo.toml");
        if let Ok(contents) = fs::read_to_string(&manifest)
            && contents.contains("[workspace]")
        {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

/// Resolves the default personal input file path for `puzzle` relative to the workspace root.
///
/// # Errors
///
/// Returns [`InputError::CurrentDir`] if the current working directory cannot be determined, or [`InputError::WorkspaceRootNotFound`] if no workspace root is found in ancestor directories.
pub fn default_input_path(puzzle: PuzzleId) -> Result<PathBuf, InputError> {
    let current_dir = env::current_dir().map_err(|source| InputError::CurrentDir { source })?;
    let root = find_workspace_root(&current_dir).ok_or(InputError::WorkspaceRootNotFound {
        start_dir: current_dir,
    })?;
    Ok(root.join(puzzle.input_relative_path()))
}

/// Reads the personal puzzle input for `puzzle` from its default workspace location, removing empty and whitespace-only lines.
///
/// # Errors
///
/// Returns an [`InputError`] if the workspace root cannot be found, the file is missing, or reading fails.
pub fn read_input(puzzle: PuzzleId) -> Result<String, InputError> {
    let path = default_input_path(puzzle)?;
    read_input_from(&path)
}

/// Reads puzzle input text from an explicit file `path`, removing empty and whitespace-only lines.
///
/// # Errors
///
/// Returns [`InputError::NotFound`] if `path` does not exist, or [`InputError::Read`] for other I/O failures.
pub fn read_input_from(path: &Path) -> Result<String, InputError> {
    let raw = fs::read_to_string(path).map_err(|source| {
        if source.kind() == io::ErrorKind::NotFound {
            InputError::NotFound {
                path: path.to_path_buf(),
            }
        } else {
            InputError::Read {
                path: path.to_path_buf(),
                source,
            }
        }
    })?;
    let lines: Vec<&str> = raw.lines().filter(|line| !line.trim().is_empty()).collect();
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests;
