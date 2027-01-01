use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub struct Sandbox(pub PathBuf);

impl Sandbox {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("telysta-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    pub fn files(&self) -> BTreeMap<String, Option<Vec<u8>>> {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|item| {
                let entry = item.unwrap();
                let data = entry
                    .file_type()
                    .unwrap()
                    .is_file()
                    .then(|| fs::read(entry.path()).unwrap());
                (entry.file_name().into_string().unwrap(), data)
            })
            .collect()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
