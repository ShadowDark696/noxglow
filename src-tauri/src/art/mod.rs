pub mod cache;
pub mod colors;
pub mod palette;

use crate::error::Result;

const MAX_ARTWORK_BYTES: usize = 12 * 1024 * 1024;

pub async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let response = client.get(url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_ARTWORK_BYTES {
        return Err(crate::error::AppError::InvalidInput(
            "artwork exceeds size limit".into(),
        ));
    }
    Ok(bytes.to_vec())
}
