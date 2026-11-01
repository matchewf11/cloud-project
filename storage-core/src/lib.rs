use aws_sdk_s3::Client;

pub trait ObjectStore {
    fn upload(&self, file_path: &str, contents: &[u8]) -> impl Future<Output = ()>;
    fn get(&self, file_path: &str) -> impl Future<Output = Vec<u8>>;
}

pub struct LocalStore;

impl ObjectStore for LocalStore {
    async fn upload(&self, _file_path: &str, _contents: &[u8]) {
        todo!();
    }

    async fn get(&self, _file_path: &str) -> Vec<u8> {
        todo!();
    }
}

impl ObjectStore for Client {
    async fn upload(&self, _file_path: &str, _contents: &[u8]) {
        todo!();
    }

    async fn get(&self, _file_path: &str) -> Vec<u8> {
        todo!();
    }
}
