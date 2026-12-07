use super::*;

const LEGEND: &str = r#"
[legend]
. = grass
^ = rock
~ = water
% = swamp
P = grass {"object": "portal"}
F = grass {"object": "flag"}
"#;

fn parse_with_legend(map: &str) -> Result<Map, MapError> {
    Map::parse(&format!("{LEGEND}\n[map]\n{map}"))
}

fn pos(column: usize, row: usize) -> TilePosition {
    TilePosition { column, row }
}

#[test]
fn parses_tiles_and_objects() {
    let map = parse_with_legend("P.~\n^%~\n..F\n").unwrap();
    let grid = map.grid();

    assert_eq!((grid.width(), grid.height()), (3, 3));
    assert_eq!(map.portal(), pos(0, 0));
    assert_eq!(map.flag(), pos(2, 2));
    assert_eq!(grid.get(pos(0, 0)), Some(&Tile::Grass));
    assert_eq!(grid.get(pos(2, 0)), Some(&Tile::Water));
    assert_eq!(grid.get(pos(0, 1)), Some(&Tile::Rock));
    assert_eq!(grid.get(pos(1, 1)), Some(&Tile::Swamp));
    assert_eq!(grid.get(pos(2, 2)), Some(&Tile::Grass));
}

#[test]
fn objects_keep_their_tiles() {
    let source = r#"
[legend]
. = grass {}
P = swamp{"object":"portal"}
F = swamp { "object" : "flag" }
[map]
P.F
"#;
    let map = Map::parse(source).unwrap();
    assert_eq!(map.grid().get(map.portal()), Some(&Tile::Swamp));
    assert_eq!(map.grid().get(map.flag()), Some(&Tile::Swamp));
}

#[test]
fn ignores_comments_trailing_whitespace_and_outer_blank_rows() {
    let source = "// header\r\n[legend]\r\n// tiles\r\n. = grass   \r\nP = grass {\"object\": \"portal\"}\r\nF = grass {\"object\": \"flag\"}\r\n[map]\r\n\r\nP.F  \r\n...\r\n\r\n";
    let map = Map::parse(source).unwrap();
    assert_eq!((map.grid().width(), map.grid().height()), (3, 2));
}

#[test]
fn any_character_can_be_a_tile() {
    let source = r#"
[legend]
# = rock
/ = grass
P = grass {"object": "portal"}
F = grass {"object": "flag"}
[map]
P/F
#//
"#;
    let map = Map::parse(source).unwrap();
    assert_eq!(map.grid().get(pos(0, 1)), Some(&Tile::Rock));
    assert_eq!(map.grid().get(pos(1, 1)), Some(&Tile::Grass));
}

#[test]
fn dev_map_is_valid() {
    let map = Map::parse(include_str!("../../../assets/maps/dev.map")).unwrap();
    assert_eq!((map.grid().width(), map.grid().height()), (32, 18));
}

fn error(source: &str) -> MapError {
    Map::parse(source).unwrap_err()
}

fn map_error(map: &str) -> MapError {
    parse_with_legend(map).unwrap_err()
}

#[test]
fn rejects_bad_sections() {
    use MapErrorKind as K;
    assert!(matches!(
        error(""),
        MapError {
            line: None,
            kind: K::MissingSection("legend")
        }
    ));
    assert!(matches!(
        error("[legend]\n. = grass"),
        MapError {
            line: None,
            kind: K::MissingSection("map")
        }
    ));
    assert!(matches!(
        error("// comment\n\n[map]\n..."),
        MapError {
            line: Some(2),
            kind: K::MissingSection("legend")
        }
    ));
    assert!(matches!(
        error(". = grass"),
        MapError {
            line: Some(0),
            kind: K::MissingSection("legend")
        }
    ));
    assert!(matches!(
        error("[legend]\n. = grass\n[legend]"),
        MapError {
            line: Some(2),
            kind: K::DuplicateSection("legend")
        }
    ));
}

#[test]
fn rejects_bad_legend_entries() {
    use MapErrorKind as K;
    let entry = |line: &str| error(&format!("[legend]\n{line}\n[map]\n")).kind;

    assert!(matches!(entry("ab = grass"), K::InvalidLegendEntry(_)));
    assert!(matches!(entry(". grass"), K::InvalidLegendEntry(_)));
    assert!(matches!(entry(". ="), K::InvalidLegendEntry(_)));
    assert!(matches!(entry(". = lava"), K::UnknownTile(name) if name == "lava"));
    assert!(matches!(entry(". = Grass"), K::UnknownTile(name) if name == "Grass"));
    for (properties, message) in [
        (r#"{"object": "tower"}"#, "unknown variant `tower`"),
        (r#"{"objekt": "portal"}"#, "unknown field `objekt`"),
    ] {
        match entry(&format!("P = grass {properties}")) {
            K::InvalidProperties(error) => {
                assert!(error.to_string().contains(message), "{error}")
            }
            other => panic!("{properties}: unexpected {other:?}"),
        }
    }
    assert!(matches!(
        error("[legend]\n. = grass\n. = rock"),
        MapError {
            line: Some(2),
            kind: K::DuplicateChar('.')
        }
    ));
}

#[test]
fn rejects_malformed_rows() {
    use MapErrorKind as K;
    // Lines are 0-based: the legend ends at line 7 and `[map]` is line 9.
    assert!(matches!(map_error("").kind, K::EmptyMap));
    assert!(matches!(
        map_error("P.F\n\n..."),
        MapError {
            line: Some(11),
            kind: K::EmptyRow
        }
    ));
    assert!(matches!(
        map_error("P.F\n....\n"),
        MapError {
            line: Some(11),
            kind: K::RaggedRow {
                expected: 3,
                found: 4
            }
        }
    ));
    assert!(matches!(
        map_error("P.F\n.x.\n"),
        MapError {
            line: Some(11),
            kind: K::UnknownChar { char: 'x', col: 1 }
        }
    ));
    assert!(matches!(
        map_error(" P.F\n").kind,
        K::UnknownChar { char: ' ', col: 0 }
    ));
}

#[test]
fn requires_exactly_one_portal_and_flag() {
    use MapErrorKind::ObjectCount;
    use MapObject::{Flag, Portal};
    assert!(matches!(
        map_error("..F").kind,
        ObjectCount {
            object: Portal,
            count: 0
        }
    ));
    assert!(matches!(
        map_error("PPF").kind,
        ObjectCount {
            object: Portal,
            count: 2
        }
    ));
    assert!(matches!(
        map_error("P..").kind,
        ObjectCount {
            object: Flag,
            count: 0
        }
    ));
    assert!(matches!(
        map_error("PFF").kind,
        ObjectCount {
            object: Flag,
            count: 2
        }
    ));
}

#[test]
fn objects_must_be_walkable_and_connected() {
    use MapErrorKind as K;
    let source = r#"
[legend]
. = grass
P = water {"object": "portal"}
F = grass {"object": "flag"}
[map]
P.F
"#;
    assert!(matches!(
        error(source).kind,
        K::ObjectNotWalkable {
            object: MapObject::Portal,
            position: TilePosition { column: 0, row: 0 },
            tile: Tile::Water
        }
    ));
    assert!(matches!(map_error("P~F\n.^.").kind, K::FlagUnreachable));
    assert!(parse_with_legend("P~F\n.%.").is_ok());
}

#[test]
fn new_rejects_objects_outside_grid() {
    assert!(matches!(
        Map::new(TerrainGrid::new(2, 2, Tile::Grass), pos(0, 0), pos(2, 0))
            .unwrap_err()
            .kind,
        MapErrorKind::ObjectOutOfBounds {
            object: MapObject::Flag,
            position: TilePosition { column: 2, row: 0 }
        }
    ));
}

#[test]
fn errors_show_one_based_positions() {
    assert_eq!(
        map_error("P.F\n.x.").to_string(),
        "line 12: column 2: char 'x' is not defined in the legend"
    );
}

#[test]
fn load_reports_path() {
    let error = Map::load("does/not/exist.map").unwrap_err();
    assert!(matches!(error, LoadMapError::Io { .. }));
    assert!(
        error
            .to_string()
            .starts_with("cannot read map does/not/exist.map: ")
    );
}
