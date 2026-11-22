use std::fmt::Display;
use futures::future::{join_all, try_join_all};
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::creds::error::CredentialsError;
use s3::error::S3Error;
use s3::Region;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("S3 bucket error: {0}")]
    S3(#[from] S3Error),

    #[error("S3 credentials error: {0}")]
    Credentials(#[from] CredentialsError),

    #[error("S3 error: {0}")]
    S3StorageError(String),

    #[error("File not found")]
    NotFound
}

#[derive(Clone)]
pub struct S3Storage {
    pub client: Bucket,
}

impl S3Storage {
    pub fn new(
        endpoint: &str,
        region: &str,
        bucket_name: &str,
        access_key: &str,
        secret_key: &str,
    ) -> Result<Self, StorageError> {
        let creds = Credentials::new(
            Some(access_key),
            Some(secret_key),
            None,
            None,
            None,
        )?;

        let region = Region::Custom {
            region: region.to_string(),
            endpoint: endpoint.to_string(),
        };

        let bucket = Bucket::new(bucket_name, region, creds)?.with_path_style();

        Ok(Self { client: *bucket })
    }

    pub fn from_bucket(bucket: Bucket) -> Self {
        Self { client: bucket }
    }

    pub async fn store(
        &self,
        key: &str,
        bytes: &[u8],
        content_type: &str,
    ) -> Result<(), StorageError> {
        self.client
            .put_object_with_content_type(key, bytes, content_type)
            .await?;

        Ok(())
    }

    /// Stores multiple files under the same base key as `{key}/{label}.{extension}`.
    /// Rolls back every upload if one fails.
    pub async fn store_bulk<L: Display, B: AsRef<[u8]>>(
        &self,
        key: &str,
        files: &[(L, B)],
        extension: &str,
        content_type: &str,
    ) -> Result<(), StorageError> {
        let keys: Vec<String> = files
            .iter()
            .map(|(label, _)| create_full_key(key, label, extension))
            .collect();

        let uploads = keys
            .iter()
            .zip(files)
            .map(|(full_key, (_, file))| self.store(full_key, file.as_ref(), content_type));

        if let Err(e) = try_join_all(uploads).await {
            let _ = join_all(keys.iter().map(|k| self.delete(k))).await;
            return Err(e);
        }

        Ok(())
    }

    pub async fn get(
        &self,
        key: &str,
    ) -> Result<(String, Vec<u8>), StorageError> {
        let response = match self.client.get_object(key).await {
            Ok(r) => {r}
            Err(S3Error::HttpFailWithBody(404, _)) => { return Err(StorageError::NotFound); }
            Err(e) => return Err(e.into()),
        };

        let bytes = response.bytes().to_vec();

        let content_type = response
            .headers()
            .get("content-type")
            .cloned()
            .unwrap_or_else(|| "application/octet-stream".to_string());

        Ok((content_type, bytes))
    }

    pub async fn delete(
        &self,
        key: &str,
    ) -> Result<(), StorageError> {
        self.client.delete_object(key).await?;

        Ok(())
    }
}

fn create_full_key<L: Display>(key: &str, label: &L, extension: &str) -> String {
    format!("{key}/{label}.{extension}")
}