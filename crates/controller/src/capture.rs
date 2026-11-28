//! Scope and transfer receipt for the read-only Arranger export.
use crate::project_address::{Element, Path};
use serde::{Deserialize, Serialize};
use std::{io::Write, sync::Arc};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Owner {
    Name(String),
    Path(Path),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scope {
    pub tracks: Vec<Owner>,
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub include_inactive: bool,
}

impl Scope {
    /// Check the Arranger interval and track/group selectors before dispatch.
    /// # Errors
    /// Returns a diagnostic for an invalid range or selector.
    pub fn validate(&self) -> Result<(), String> {
        match (self.from, self.to) {
            (None, None) => {}
            (Some(a), Some(b)) if a.is_finite() && b.is_finite() && a >= 0.0 && b > a => {}
            _ => return Err("Supply both finite bounds for a nonempty Arranger interval".into()),
        }
        for owner in &self.tracks {
            match owner {
                Owner::Name(name) if !name.is_empty() && !name.contains('\0') => (),
                Owner::Path(path)
                    if matches!(
                        path.elements.last(),
                        Some(Element::Track { .. } | Element::Group { .. })
                    ) =>
                {
                    path.validate()?;
                }
                _ => return Err("Capture selectors must identify tracks or groups".into()),
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub(crate) struct Transfer {
    file: Option<tempfile::NamedTempFile>,
    next: u64,
}

impl Transfer {
    pub(crate) fn push(&mut self, index: u64, data: &str) -> std::io::Result<()> {
        use base64::Engine;
        if index != self.next {
            return Err(std::io::Error::other(
                "Missing or out-of-order capture chunk",
            ));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(std::io::Error::other)?;
        if bytes.is_empty() || bytes.len() > 256 * 1024 {
            return Err(std::io::Error::other("Invalid capture chunk length"));
        }
        let file = match &mut self.file {
            Some(file) => file,
            None => self.file.insert(tempfile::NamedTempFile::new()?),
        };
        file.write_all(&bytes)?;
        self.next = self
            .next
            .checked_add(1)
            .ok_or_else(|| std::io::Error::other("Capture sequence overflow"))?;
        Ok(())
    }

    pub(crate) fn finish(mut self, count: u64) -> std::io::Result<Arc<tempfile::NamedTempFile>> {
        if count != self.next {
            return Err(std::io::Error::other("Incomplete capture transfer"));
        }
        let mut file = self
            .file
            .take()
            .ok_or_else(|| std::io::Error::other("Empty capture transfer"))?;
        file.flush()?;
        Ok(Arc::new(file))
    }
}

pub(crate) fn verify(
    mut file: std::fs::File,
    scope: &Scope,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead, Read, Seek, SeekFrom};
    let mut header = String::new();
    std::io::BufReader::new(&mut file).read_line(&mut header)?;
    let header: serde_json::Value = serde_json::from_str(&header)?;
    if header["type"] != "header"
        || header["version"] != 3
        || header["request"] != serde_json::to_value(scope)?
        || scope
            .from
            .is_some_and(|from| header["from"].as_f64() != Some(from))
        || scope.to.is_some_and(|to| header["to"].as_f64() != Some(to))
    {
        return Err("Capture header differs from requested scope".into());
    }
    let tail = file.metadata()?.len().min(1024);
    file.seek(SeekFrom::End(-i64::try_from(tail)?))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if bytes.pop() != Some(b'\n') {
        return Err("Capture stream lacks a complete ending".into());
    }
    let last = bytes
        .rsplit(|&byte| byte == b'\n')
        .next()
        .ok_or("Empty capture ending")?;
    let end: serde_json::Value = serde_json::from_slice(last)?;
    if end["type"] != "end"
        || end["document"] != header["document"]
        || end["revision"] != header["revision"]
    {
        return Err("Capture document or revision changed before completion".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    // The previous one-frame and offline file caps were 16 and 64 MiB.
    // Sequencing and completion must work above both aggregate sizes.
    #[test]
    fn stages_large_capture_without_an_aggregate_limit() {
        let mut transfer = Transfer::default();
        let bytes = vec![b'x'; 256 * 1024];
        let chunk = base64::engine::general_purpose::STANDARD.encode(&bytes);
        assert!(transfer.push(1, &chunk).is_err());
        assert!(Transfer::default().finish(1).is_err());
        let count = 257;
        for index in 0..count {
            transfer.push(index, &chunk).unwrap();
        }
        let artifact = transfer.finish(count).unwrap();
        assert_eq!(
            artifact.as_file().metadata().unwrap().len(),
            count * 256 * 1024
        );
    }
}
