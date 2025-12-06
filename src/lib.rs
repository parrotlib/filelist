use anyhow::Error;

pub mod args;

pub fn list_files(dir: &str) -> Result<Vec<String>, Error> {
    use std::fs;

    match fs::read_dir(dir) {
        Ok(files_iter) => {
            let mut files = Vec::new();
            for entry in files_iter {
                let entry = entry?;
                let file_name = entry.file_name().into_string().unwrap_or_default();
                files.push(file_name);
            }
            Ok(files)
        },
        Err(e) => {
            Err(Error::new(e))
        }
    }
}
