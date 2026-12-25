//! Plain JSON frame bodies. The socket's length prefix bounds each complete message.
use std::{io, sync::Arc};
use tokio::io::AsyncWriteExt;

pub const MAX_ENCODED_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_DECODED_BYTES: usize = MAX_ENCODED_BYTES;
/// # Errors
/// Refuses an empty or oversized message; never compresses or truncates it.
pub fn encode(bytes: Vec<u8>) -> io::Result<Vec<u8>> {
    if bytes.is_empty() || bytes.len() > MAX_ENCODED_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "JSON message exceeds socket limit",
        ));
    }
    Ok(bytes)
}
/// # Errors
/// Refuses an empty or oversized message.
pub fn decode(bytes: Vec<u8>) -> io::Result<Vec<u8>> {
    encode(bytes)
}

#[derive(Default)]
pub(crate) struct Transfer {
    staged: Option<(tempfile::NamedTempFile, tokio::fs::File)>,
    next: u64,
}

impl Transfer {
    pub(crate) async fn push(&mut self, index: u64, data: &str) -> io::Result<()> {
        use base64::Engine;
        if index != self.next {
            return Err(io::Error::other("Missing or out-of-order transfer chunk"));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(io::Error::other)?;
        if bytes.is_empty() || bytes.len() > 256 * 1024 {
            return Err(io::Error::other("Invalid transfer chunk length"));
        }
        let (_, writer) = if let Some(staged) = &mut self.staged {
            staged
        } else {
            let staged = tokio::task::spawn_blocking(|| {
                let file = tempfile::NamedTempFile::new()?;
                let writer = tokio::fs::File::from_std(file.reopen()?);
                Ok::<_, io::Error>((file, writer))
            })
            .await
            .map_err(io::Error::other)??;
            self.staged.insert(staged)
        };
        writer.write_all(&bytes).await?;
        self.next = self
            .next
            .checked_add(1)
            .ok_or_else(|| io::Error::other("Transfer sequence overflow"))?;
        Ok(())
    }

    pub(crate) async fn finish(mut self, count: u64) -> io::Result<Arc<tempfile::NamedTempFile>> {
        if count != self.next {
            return Err(io::Error::other("Incomplete transfer"));
        }
        let (file, mut writer) = self
            .staged
            .take()
            .ok_or_else(|| io::Error::other("Empty transfer"))?;
        writer.flush().await?;
        Ok(Arc::new(file))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    // The previous one-frame and offline file caps were 16 and 64 MiB.
    // Sequencing and completion must work above both aggregate sizes.
    #[tokio::test]
    async fn stages_large_transfer_without_an_aggregate_limit() {
        let mut transfer = Transfer::default();
        let bytes = vec![b'x'; 256 * 1024];
        let chunk = base64::engine::general_purpose::STANDARD.encode(&bytes);
        assert!(transfer.push(1, &chunk).await.is_err());
        assert!(Transfer::default().finish(1).await.is_err());
        let count = 257;
        for index in 0..count {
            transfer.push(index, &chunk).await.unwrap();
        }
        let artifact = transfer.finish(count).await.unwrap();
        assert_eq!(
            artifact.as_file().metadata().unwrap().len(),
            count * 256 * 1024
        );
    }
}
