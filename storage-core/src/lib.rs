use aws_sdk_s3::Client;

pub trait ObjectStore {
    fn upload(&self, file_path: &str) -> impl Future<Output = ()> + Send;
}

pub struct LocalStore;

impl ObjectStore for LocalStore {
    async fn upload(&self, file_path: &str) {}
}

impl ObjectStore for Client {
    async fn upload(&self, file_path: &str) {}
}
