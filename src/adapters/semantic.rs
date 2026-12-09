use crate::{
    Context, Result, ensure,
    palette::{Colors, Palette, colors::Color},
};
use serde::Deserialize;
use std::{collections::BTreeMap, io::Read};

#[derive(Deserialize)]
pub(super) struct SemanticPalette {
    pub(super) version: u32,
    name: String,
    colors: BTreeMap<String, Color>,
}

impl SemanticPalette {
    pub(super) fn read() -> Result<Self> {
        let palette: Self = read_document()?;
        ensure!(palette.version == 1, "unsupported desktop palette version");
        Ok(palette)
    }

    pub(super) fn color(&self, role: &str) -> Result<Color> {
        self.colors
            .get(role)
            .copied()
            .with_context(|| format!("missing role {role}"))
    }

    pub(super) fn history_palette(&self) -> Result<Palette> {
        Ok(Palette {
            name: self.name.clone(),
            author: None,
            colors: Colors {
                background: self.color("background")?,
                surface: self.color("surface")?,
                surface_alt: self.color("surfaceAlt")?,
                border: self.color("border")?,
                foreground: self.color("foreground")?,
                muted: self.color("foregroundMuted")?,
                primary: self.color("accent")?,
                secondary: self.color("accentSecondary")?,
                error: self.color("error")?,
                warning: self.color("warning")?,
                success: self.color("success")?,
            },
            ansi: BTreeMap::new(),
        })
    }
}

pub(super) fn read_document<T: serde::de::DeserializeOwned>() -> Result<T> {
    let mut bytes = Vec::new();
    std::io::stdin().take(65_537).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 65_536, "desktop palette exceeds 64 KiB");
    Ok(serde_json::from_slice(&bytes)?)
}
