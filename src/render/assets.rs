//! Loading of the graphical assets and shared access to them for rendering.

use macroquad::texture::{FilterMode, Image, Texture2D};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use thiserror::Error;

const ASSETS_DIR: &str = "assets";

/// Number of texture variants per terrain type.
pub const TERRAIN_VARIANTS: usize = 4;

/// Terrain types that have textures, each with [`TERRAIN_VARIANTS`] variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TerrainTexture {
    Grass,
    Rock,
    Sand,
    Swamp,
    Water,
}

impl TerrainTexture {
    const ALL: [Self; 5] = [
        Self::Grass,
        Self::Rock,
        Self::Sand,
        Self::Swamp,
        Self::Water,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Grass => "grass",
            Self::Rock => "rock",
            Self::Sand => "sand",
            Self::Swamp => "swamp",
            Self::Water => "water",
        }
    }
}

/// Identifies a texture in the assets directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureId {
    /// The variant index is 0-based and below [`TERRAIN_VARIANTS`].
    Terrain(TerrainTexture, usize),
    Archer,
    ArcherBuffed,
    Barricade,
    Flame,
    FlameBuffed,
    Frost,
    FrostBuffed,
    Wizard,
    WizardBuffed,
    Bat,
    Crab,
    GiantCrab,
    Portal,
    Flag,
    HealthBarEmpty,
    HealthBarFull,
}

impl TextureId {
    const OTHERS: [Self; 16] = [
        Self::Archer,
        Self::ArcherBuffed,
        Self::Barricade,
        Self::Flame,
        Self::FlameBuffed,
        Self::Frost,
        Self::FrostBuffed,
        Self::Wizard,
        Self::WizardBuffed,
        Self::Bat,
        Self::Crab,
        Self::GiantCrab,
        Self::Portal,
        Self::Flag,
        Self::HealthBarEmpty,
        Self::HealthBarFull,
    ];

    /// Returns every texture, terrain variants included.
    fn all() -> impl Iterator<Item = Self> {
        TerrainTexture::ALL
            .into_iter()
            .flat_map(|terrain| (0..TERRAIN_VARIANTS).map(move |i| Self::Terrain(terrain, i)))
            .chain(Self::OTHERS)
    }

    /// Path relative to the assets directory.
    fn file(self) -> String {
        let file = match self {
            Self::Terrain(terrain, i) => return format!("tiles/{}_{}.png", terrain.name(), i + 1),
            Self::Archer => "structures/archer",
            Self::ArcherBuffed => "structures/archer_buffed",
            Self::Barricade => "structures/barricade",
            Self::Flame => "structures/flame",
            Self::FlameBuffed => "structures/flame_buffed",
            Self::Frost => "structures/frost",
            Self::FrostBuffed => "structures/frost_buffed",
            Self::Wizard => "structures/wizard",
            Self::WizardBuffed => "structures/wizard_buffed",
            Self::Bat => "enemies/bat",
            Self::Crab => "enemies/crab",
            Self::GiantCrab => "enemies/giant_crab",
            Self::Portal => "objects/spawn_portal",
            Self::Flag => "objects/goal_flag",
            Self::HealthBarEmpty => "ui/health_bar_empty",
            Self::HealthBarFull => "ui/health_bar_full",
        };
        format!("{file}.png")
    }

    fn path(self) -> PathBuf {
        Path::new(ASSETS_DIR).join(self.file())
    }
}

/// All textures, loaded once and shared by the rendering code.
pub struct Assets {
    textures: HashMap<TextureId, Texture2D>,
}

impl Assets {
    /// Loads every texture with nearest-neighbor filtering, so pixel art stays sharp when scaled.
    ///
    /// Requires an active Macroquad context.
    ///
    /// # Errors
    ///
    /// Returns [`LoadTextureError`] for the first texture that cannot be read or decoded.
    pub fn load() -> Result<Self, LoadTextureError> {
        let textures = TextureId::all()
            .map(|id| {
                let texture = Texture2D::from_image(&read_image(&id.path())?);
                texture.set_filter(FilterMode::Nearest);
                Ok((id, texture))
            })
            .collect::<Result<_, LoadTextureError>>()?;
        Ok(Self { textures })
    }

    /// # Panics
    ///
    /// Panics if a terrain variant is not below [`TERRAIN_VARIANTS`].
    // Used by textured map rendering.
    #[expect(dead_code)]
    pub fn texture(&self, id: TextureId) -> &Texture2D {
        self.textures
            .get(&id)
            .unwrap_or_else(|| panic!("{id:?} is not a loaded texture"))
    }
}

fn read_image(path: &Path) -> Result<Image, LoadTextureError> {
    let bytes = std::fs::read(path).map_err(|source| LoadTextureError::Io {
        path: path.to_owned(),
        source,
    })?;
    Image::from_file_with_format(&bytes, None).map_err(|error| LoadTextureError::Invalid {
        path: path.to_owned(),
        // Macroquad's own `Display` only prints its `Debug` output.
        reason: match error {
            macroquad::Error::ImageError(error) => error.to_string(),
            error => format!("{error:?}"),
        },
    })
}

/// Error returned when loading a texture file fails.
#[derive(Debug, Error)]
pub enum LoadTextureError {
    #[error("cannot read texture {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid texture {}: {reason}", .path.display())]
    Invalid { path: PathBuf, reason: String },
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_texture_is_a_readable_image() {
        for id in TextureId::all() {
            let image = read_image(&id.path()).unwrap_or_else(|error| panic!("{error}"));
            assert!(image.width > 0 && image.height > 0, "{id:?}");
        }
    }

    #[test]
    fn every_texture_has_its_own_file() {
        let paths: HashSet<_> = TextureId::all().map(TextureId::path).collect();
        assert_eq!(paths.len(), TextureId::all().count());
    }

    #[test]
    fn every_asset_image_is_loaded() {
        let loaded: HashSet<_> = TextureId::all().map(TextureId::path).collect();
        for dir in ["tiles", "structures", "enemies", "objects", "ui"] {
            for entry in std::fs::read_dir(Path::new(ASSETS_DIR).join(dir)).unwrap() {
                let path = entry.unwrap().path();
                assert!(loaded.contains(&path), "{} is never loaded", path.display());
            }
        }
    }

    #[test]
    fn missing_file_names_the_path() {
        let error = read_image(Path::new("assets/missing.png")).unwrap_err();
        assert!(matches!(error, LoadTextureError::Io { .. }));
        assert!(
            error
                .to_string()
                .starts_with("cannot read texture assets/missing.png: ")
        );
    }

    #[test]
    fn invalid_image_names_the_path() {
        let error = read_image(Path::new("assets/maps/dev.map")).unwrap_err();
        assert!(matches!(error, LoadTextureError::Invalid { .. }));
        assert!(
            error
                .to_string()
                .starts_with("invalid texture assets/maps/dev.map: ")
        );
    }
}
