use crate::models::StudySession;
use crate::models::StudyLogData;
use std::path::PathBuf;
use std::fs;

pub fn save_sessions(sessions: &[StudySession]) {
    // Save sessions to JSON
    
}

pub fn load_sessions() -> Vec<StudySession> {
    // Retrieve sessions from JSON
    todo!()
}

pub fn get_storage_path() -> Option<PathBuf>{
    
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
    let path = match get_storage_path(){

        Some(path) => path,
        None => {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::Notfound,
                "Could not determine storage directory",
            )));
        }
    }

    if !path.exists(){
        return Ok(StudyLogData {
            next_id: 1,
            sessions: Vec::new(),
        });
    }
}