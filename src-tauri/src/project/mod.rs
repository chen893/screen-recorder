//! Project management module
//!
//! Handles project storage, loading, and metadata.

pub mod storage;

use crate::types::Project;
use crate::Result;
use std::path::PathBuf;

/// Get the projects directory path
pub fn get_projects_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(videos) = dirs::video_dir() {
            return videos.join("智录屏").join("Projects");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            return home.join("Movies").join("智录屏").join("Projects");
        }
    }
    PathBuf::from("Projects")
}

/// Get the path to a specific project
pub fn get_project_path(project_id: &str) -> PathBuf {
    get_projects_dir().join(project_id)
}

/// Create a new project directory structure
pub fn create_project_dir(project_id: &str) -> Result<PathBuf> {
    let project_path = get_project_path(project_id);

    // Create directories
    std::fs::create_dir_all(project_path.join("raw"))?;
    std::fs::create_dir_all(project_path.join("meta"))?;
    std::fs::create_dir_all(project_path.join("exports"))?;

    Ok(project_path)
}

/// Load a project from disk
pub fn load_project(project_id: &str) -> Result<Project> {
    let project_path = get_project_path(project_id);
    let project_file = project_path.join("project.json");

    if !project_file.exists() {
        return Err(crate::Error::ProjectNotFound(project_id.to_string()));
    }

    let content = std::fs::read_to_string(&project_file)?;
    let project: Project = serde_json::from_str(&content)?;

    Ok(project)
}

/// Save a project to disk
pub fn save_project(project: &Project) -> Result<()> {
    let project_path = get_project_path(&project.project_id);
    let project_file = project_path.join("project.json");

    let content = serde_json::to_string_pretty(project)?;
    std::fs::write(&project_file, content)?;

    Ok(())
}

/// List all projects
pub fn list_all_projects() -> Result<Vec<String>> {
    let projects_dir = get_projects_dir();

    if !projects_dir.exists() {
        return Ok(vec![]);
    }

    let mut project_ids = Vec::new();
    for entry in std::fs::read_dir(projects_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let project_file = entry.path().join("project.json");
            if project_file.exists() {
                if let Some(name) = entry.file_name().to_str() {
                    project_ids.push(name.to_string());
                }
            }
        }
    }

    Ok(project_ids)
}

/// Delete a project from disk
pub fn delete_project_dir(project_id: &str) -> Result<u64> {
    let project_path = get_project_path(project_id);

    if !project_path.exists() {
        return Err(crate::Error::ProjectNotFound(project_id.to_string()));
    }

    // Calculate size before deletion
    let size = calculate_dir_size(&project_path)?;

    // Delete the directory
    std::fs::remove_dir_all(&project_path)?;

    Ok(size)
}

/// Calculate directory size recursively
fn calculate_dir_size(path: &PathBuf) -> Result<u64> {
    let mut size = 0;

    if path.is_file() {
        return Ok(std::fs::metadata(path)?.len());
    }

    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();

        if entry_path.is_file() {
            size += std::fs::metadata(&entry_path)?.len();
        } else if entry_path.is_dir() {
            size += calculate_dir_size(&entry_path)?;
        }
    }

    Ok(size)
}
