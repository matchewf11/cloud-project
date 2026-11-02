use aws_sdk_s3::Client;
use std::{
    path::{Path, PathBuf},
    result,
};
use tokio::fs;

#[derive(Debug)]
pub struct Error;

pub type Result<T> = result::Result<T, Error>;

pub trait ObjectStore {
    fn upload<T: AsRef<Path>>(
        &self,
        file_path: T,
        contents: &[u8],
    ) -> impl Future<Output = Result<()>>;
    fn get<T: AsRef<Path>>(&self, file_path: T) -> impl Future<Output = Result<Vec<u8>>>;
    fn bucket() -> &'static str;
}

pub struct LocalStore;

impl ObjectStore for LocalStore {
    async fn upload<T: AsRef<Path>>(&self, file_path: T, contents: &[u8]) -> Result<()> {
        let mut p = PathBuf::from(Self::bucket());
        p.push(file_path);
        let p = p.as_path();
        fs::create_dir_all(p.parent().unwrap()).await.unwrap();
        fs::write(p, contents).await.unwrap();
        Ok(())
    }

    async fn get<T: AsRef<Path>>(&self, file_path: T) -> Result<Vec<u8>> {
        let path = Path::new(Self::bucket()).join(file_path);
        Ok(fs::read(path).await.unwrap())
    }

    fn bucket() -> &'static str {
        "test-bucket"
    }
}

impl ObjectStore for Client {
    async fn upload<T: AsRef<Path>>(&self, _file_path: T, _contents: &[u8]) -> Result<()> {
        todo!();
    }

    async fn get<T: AsRef<Path>>(&self, _file_path: T) -> Result<Vec<u8>> {
        todo!();
    }

    fn bucket() -> &'static str {
        todo!();
    }
}
