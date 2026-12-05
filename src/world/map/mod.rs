//! Map representation, file parsing and validation.
//!
//! Map files contain a `[legend]` section followed by a `[map]` section:
//!
//! ```text
//! // Comments are allowed before and inside [legend].
//! [legend]
//! . = grass
//! ^ = rock
//! ~ = water
//! % = swamp
//! P = grass {"object": "portal"}
//! F = grass {"object": "flag"}
//!
//! [map]
//! P..~...
//! .^^~.%.
//! ...~..F
//! ```
//!
//! Legend entries map a single non-whitespace char to a [`Tile`] and an optional JSON object
//! of properties (`"object"`: `"portal"` or `"flag"`). A valid map has exactly one portal
//! and one flag on walkable tiles, connected by a walkable path.

use super::TilePosition;
use super::pathfinding::FlowField;
use super::terrain::{TerrainGrid, Tile};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// An object placed on a map tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MapObject {
    Portal,
    Flag,
}

impl fmt::Display for MapObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MapObject::Portal => "portal",
            MapObject::Flag => "flag",
        })
    }
}

impl Tile {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "grass" => Some(Tile::Grass),
            "rock" => Some(Tile::Rock),
            "swamp" => Some(Tile::Swamp),
            "water" => Some(Tile::Water),
            _ => None,
        }
    }
}

/// A validated tile grid with portal and flag positions and the flow field towards the flag.
#[derive(Debug, Clone)]
pub struct Map {
    grid: TerrainGrid,
    portal: TilePosition,
    flag: TilePosition,
    flow_field: FlowField,
}

impl Map {
    /// Creates a validated map from a grid and object positions.
    ///
    /// # Errors
    ///
    /// Returns [`MapError`] if the portal or flag is out of bounds, unwalkable or disconnected.
    pub fn new(
        grid: TerrainGrid,
        portal: TilePosition,
        flag: TilePosition,
    ) -> Result<Self, MapError> {
        for (object, position) in [(MapObject::Portal, portal), (MapObject::Flag, flag)] {
            match grid.get(position) {
                None => return Err(MapErrorKind::ObjectOutOfBounds { object, position }.into()),
                Some(&tile) if !tile.is_walkable() => {
                    return Err(MapErrorKind::ObjectNotWalkable {
                        object,
                        position,
                        tile,
                    }
                    .into());
                }
                Some(_) => {}
            }
        }
        let flow_field = FlowField::compute(&grid, flag)
            .filter(|field| field.is_reachable(portal))
            .ok_or(MapErrorKind::FlagUnreachable)?;
        Ok(Self {
            grid,
            portal,
            flag,
            flow_field,
        })
    }

    /// Parses and validates a map from text.
    ///
    /// # Errors
    ///
    /// Returns [`MapError`] if the input is malformed or fails validation.
    pub fn parse(source: &str) -> Result<Self, MapError> {
        let mut lines = source.trim_end().lines().enumerate();
        let legend = parse_legend(&mut lines)?;
        let rows: Vec<_> = lines
            .map(|(index, row)| (index, row.trim_end()))
            .skip_while(|(_, row)| row.is_empty())
            .collect();
        build_map(&legend, &rows)
    }

    /// Loads and validates a map from a file.
    ///
    /// # Errors
    ///
    /// Returns [`LoadMapError`] if reading, parsing or validating the file fails.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, LoadMapError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|source| LoadMapError::Io {
            path: path.to_owned(),
            source,
        })?;
        Self::parse(&text).map_err(|source| LoadMapError::Invalid {
            path: path.to_owned(),
            source,
        })
    }

    pub fn grid(&self) -> &TerrainGrid {
        &self.grid
    }

    #[cfg_attr(not(test), expect(dead_code))]
    pub fn portal(&self) -> TilePosition {
        self.portal
    }

    #[cfg_attr(not(test), expect(dead_code))]
    pub fn flag(&self) -> TilePosition {
        self.flag
    }

    pub(super) fn flow_field(&self) -> &FlowField {
        &self.flow_field
    }
}

/// The optional JSON object after a legend entry's tile type.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct LegendProperties {
    object: Option<MapObject>,
}

fn parse_legend<'a>(
    lines: impl Iterator<Item = (usize, &'a str)>,
) -> Result<HashMap<char, (Tile, LegendProperties)>, MapError> {
    let mut lines = lines
        .map(|(index, line)| (index, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with("//"));

    match lines.next() {
        Some((_, "[legend]")) => {}
        Some((index, _)) => {
            return Err(MapError::at(index, MapErrorKind::MissingSection("legend")));
        }
        None => return Err(MapErrorKind::MissingSection("legend").into()),
    }

    let mut legend = HashMap::new();
    for (i, line) in lines {
        let at = |kind| MapError::at(i, kind);
        match line {
            "[map]" => return Ok(legend),
            "[legend]" => return Err(at(MapErrorKind::DuplicateSection("legend"))),
            entry => {
                let (char, entry) = parse_legend_entry(entry).map_err(at)?;
                if legend.insert(char, entry).is_some() {
                    return Err(at(MapErrorKind::DuplicateChar(char)));
                }
            }
        }
    }
    Err(MapErrorKind::MissingSection("map").into())
}

/// `<char> = <tile> [{"key": "value", ...}]`.
fn parse_legend_entry(line: &str) -> Result<(char, (Tile, LegendProperties)), MapErrorKind> {
    let invalid = |reason: &str| MapErrorKind::InvalidLegendEntry(reason.to_owned());

    let mut chars = line.chars();
    let char = chars.next().ok_or_else(|| invalid("missing char"))?;
    let rest = chars
        .as_str()
        .trim_start()
        .strip_prefix('=')
        .ok_or_else(|| invalid("expected `<char> = <tile>`"))?
        .trim_start();

    let name_end = rest
        .find(|c: char| c.is_whitespace() || c == '{')
        .unwrap_or(rest.len());
    let (name, properties) = rest.split_at(name_end);
    if name.is_empty() {
        return Err(invalid("missing tile type after `=`"));
    }
    let tile = Tile::from_name(name).ok_or_else(|| MapErrorKind::UnknownTile(name.to_owned()))?;

    let properties = match properties.trim() {
        "" => LegendProperties::default(),
        json => serde_json::from_str(json)?,
    };
    Ok((char, (tile, properties)))
}

fn build_map(
    legend: &HashMap<char, (Tile, LegendProperties)>,
    rows: &[(usize, &str)],
) -> Result<Map, MapError> {
    let Some(&(_, first_row)) = rows.first() else {
        return Err(MapErrorKind::EmptyMap.into());
    };
    let width = first_row.chars().count();
    let mut grid = TerrainGrid::new(width, rows.len(), Tile::Grass);
    let mut portals = Vec::new();
    let mut flags = Vec::new();

    for (row, &(line_index, line)) in rows.iter().enumerate() {
        let at = |kind: MapErrorKind| MapError::at(line_index, kind);
        if line.is_empty() {
            return Err(at(MapErrorKind::EmptyRow));
        }
        let found = line.chars().count();
        if found != width {
            return Err(at(MapErrorKind::RaggedRow {
                expected: width,
                found,
            }));
        }
        for (col, char) in line.chars().enumerate() {
            let (tile, properties) = legend
                .get(&char)
                .ok_or(at(MapErrorKind::UnknownChar { char, col }))?;
            let pos = TilePosition { column: col, row };
            grid[pos] = *tile;
            match properties.object {
                Some(MapObject::Portal) => portals.push(pos),
                Some(MapObject::Flag) => flags.push(pos),
                None => {}
            }
        }
    }

    let portal = single(MapObject::Portal, &portals)?;
    let flag = single(MapObject::Flag, &flags)?;
    Map::new(grid, portal, flag)
}

fn single(object: MapObject, positions: &[TilePosition]) -> Result<TilePosition, MapError> {
    match positions {
        [position] => Ok(*position),
        _ => Err(MapErrorKind::ObjectCount {
            object,
            count: positions.len(),
        }
        .into()),
    }
}

/// Error returned when a map is malformed or invalid.
#[derive(Debug, Error)]
#[error("{}{kind}", line_prefix(*.line))]
pub struct MapError {
    pub line: Option<usize>,
    pub kind: MapErrorKind,
}

impl MapError {
    fn at(line: usize, kind: MapErrorKind) -> Self {
        Self {
            line: Some(line),
            kind,
        }
    }
}

impl From<MapErrorKind> for MapError {
    fn from(kind: MapErrorKind) -> Self {
        Self { line: None, kind }
    }
}

fn line_prefix(line: Option<usize>) -> String {
    line.map(|line| format!("line {}: ", line + 1))
        .unwrap_or_default()
}

/// Formats a position 1-based, like line numbers and editor columns.
fn tile_label(position: &TilePosition) -> String {
    format!("column {}, row {}", position.column + 1, position.row + 1)
}

#[derive(Debug, Error)]
pub enum MapErrorKind {
    #[error("missing [{0}] section")]
    MissingSection(&'static str),
    #[error("duplicate [{0}] section")]
    DuplicateSection(&'static str),
    #[error("invalid legend entry: {0}")]
    InvalidLegendEntry(String),
    #[error("char {0:?} is defined twice")]
    DuplicateChar(char),
    #[error("unknown tile {0:?}, expected one of grass, rock, swamp, water")]
    UnknownTile(String),
    #[error("invalid tile properties: {0}")]
    InvalidProperties(#[from] serde_json::Error),
    #[error("the [map] section contains no rows")]
    EmptyMap,
    #[error("empty row inside the map")]
    EmptyRow,
    #[error(
        "row has {found} tiles, but the first row has {expected}. All rows must be equally long"
    )]
    RaggedRow { expected: usize, found: usize },
    /// `col` is 0-based.
    #[error("column {}: char {char:?} is not defined in the legend", .col + 1)]
    UnknownChar { char: char, col: usize },
    #[error("the map must contain exactly one {object}, found {count}")]
    ObjectCount { object: MapObject, count: usize },
    #[error("{object} at {} lies outside the map", tile_label(.position))]
    ObjectOutOfBounds {
        object: MapObject,
        position: TilePosition,
    },
    #[error("{object} at {} is on {tile:?}, which enemies cannot walk on", tile_label(.position))]
    ObjectNotWalkable {
        object: MapObject,
        position: TilePosition,
        tile: Tile,
    },
    #[error("there is no walkable path from the portal to the flag")]
    FlagUnreachable,
}

/// Error returned when loading a map file fails.
#[derive(Debug, Error)]
pub enum LoadMapError {
    #[error("cannot read map {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid map {}: {source}", .path.display())]
    Invalid { path: PathBuf, source: MapError },
}

#[cfg(test)]
mod tests;
