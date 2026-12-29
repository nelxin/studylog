use crate::models::StudyLogData;
use std::fs;
use std::path::PathBuf;

pub fn get_storage_path() -> Option<PathBuf> {
    let mut path = dirs::data_dir()?;

    path.push("studylog");
    path.push("studylog.json");

    Some(path)
}

pub fn ensure_storage_directory(path: &PathBuf) -> std::io::Result<()> {
    let directory = match path.parent() {
        Some(directory) => directory,
        None => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Invalid storage path",
            ));
        }
    };

    fs::create_dir_all(directory)?;

    Ok(())
}

pub fn load_data() -> Result<StudyLogData, Box<dyn std::error::Error>> {
    let path = match get_storage_path() {
        Some(path) => path,
        None => {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Could not determine storage directory",
            )));
        }
    };

    load_data_from_path(&path)
}

pub fn save_data(data: &StudyLogData) -> Result<(), Box<dyn std::error::Error>> {
    let path = match get_storage_path() {
        Some(path) => path,
        None => {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Could not determine storage directory",
            )));
        }
    };

    save_data_to_path(&path, data)
}

pub fn load_data_from_path(path: &PathBuf) -> Result<StudyLogData, Box<dyn std::error::Error>> {
    if !path.exists() {
        return Ok(StudyLogData {
            next_id: 1,
            sessions: Vec::new(),
        });
    }

    let contents = fs::read_to_string(&path)?;

    let data: StudyLogData = serde_json::from_str(&contents)?;

    Ok(data)
}

pub fn save_data_to_path(
    path: &PathBuf,
    data: &StudyLogData,
) -> Result<(), Box<dyn std::error::Error>> {
    ensure_storage_directory(&path)?;

    let contents = serde_json::to_string_pretty(&data)?;

    let temp_path = path.with_extension("json.tmp");

    fs::write(&temp_path, contents)?;

    if let Err(error) = fs::rename(&temp_path, &path) {
        let _ = fs::remove_file(&temp_path);
        return Err(Box::new(error));
    }

    Ok(())
}
