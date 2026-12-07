//! Asset-backed, 1024x768-logical in-game minimap presentation.
//!
//! The caller owns the live map entities and GPU texture. `MiniMapData::load`
//! decodes the map's static minimap once; `render` composes that bitmap, legacy
//! frame art, portals, and caller-provided actor markers into a compact panel.

use std::sync::Arc;
use std::time::Instant;

use fontdue::Font;
use openstory_assets::{Bitmap, NodeValue, NxArchive, NxNode};
use openstory_core::viewport::LogicalSize;

const DEFAULT_X: f32 = 0.0;
const DEFAULT_Y: f32 = 0.0;
const DEFAULT_MAP_ZOOM: f32 = 1.5;
const MAX_MAP_ID: i32 = 999_999_999;
const MAX_MAP_BITMAP_SIDE: u32 = 4096;
const MAX_UI_BITMAP_SIDE: u32 = 2048;
const MAX_DYNAMIC_MARKERS: usize = 1024;
const MAX_CUSTOM_MARKER_SIDE: u32 = 512;
const MAX_PORTALS: usize = 512;
const MAX_MAP_LABEL_CHARS: usize = 80;
const MAP_LABEL_SIZE: f32 = 13.0;
const MAP_LABEL_OUTLINE: [u8; 3] = [20, 24, 32];
const EXPANDED_LABEL_X: f32 = 48.0;
const EXPANDED_LABEL_RIGHT_INSET: f32 = 10.0;
const NPC_TOOLTIP_SIZE: f32 = 12.0;
const NPC_PIN_SCALE: f32 = 0.75;
const SEARCH_WIDTH: f32 = 142.0;
const SEARCH_TOP: f32 = 29.0;
const SEARCH_HEIGHT: f32 = 20.0;
const SEARCH_LIST_TOP: f32 = 51.0;
const SEARCH_ROW_HEIGHT: f32 = 18.0;
const SEARCH_VISIBLE_ROWS: usize = 5;
const SEARCH_TEXT_SIZE: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum MarkerKind {
    Player,
    Npc,
    Mob,
    OtherPlayer,
}

#[derive(Clone, Copy)]
pub(super) struct MarkerSprite<'a> {
    /// BGRA pixels for a single standing frame or other compact marker image.
    pub pixels: &'a [u8],
    pub width: u32,
    pub height: u32,
    /// Sprite origin measured from the top-left; map position anchors at origin.
    pub origin_x: f32,
    pub origin_y: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Marker<'a> {
    pub kind: MarkerKind,
    /// Position in map world coordinates, before the NX minimap transform.
    pub x: f32,
    pub y: f32,
    pub facing_left: bool,
    pub name: Option<&'a str>,
    pub npc_object_id: Option<i32>,
    /// Optional caller-owned actor frame. When present, the legacy minimap actor
    /// scale is applied; otherwise a small `MapHelper.img/minimap` icon is used.
    pub sprite: Option<MarkerSprite<'a>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Presentation {
    Collapsed,
    Normal,
    Expanded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HitAction {
    Expand,
    Collapse,
    OpenWorldMap,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HitRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl HitRect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HitRegion {
    pub action: HitAction,
    /// Absolute logical-screen coordinates, compatible with the shared viewport.
    pub bounds: HitRect,
}

pub(super) struct Panel {
    pub x: f32,
    pub y: f32,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub hit_regions: Vec<HitRegion>,
    pub npc_hit_regions: Vec<NpcHitRegion>,
    pub search: Option<SearchLayout>,
}

#[derive(Default)]
pub(super) struct NpcSearch {
    pub focused: bool,
    pub layout: Option<SearchLayout>,
    pub key_text_for_ime_dedup: Option<String>,
    query: String,
    caret: usize,
    first_result: usize,
    active_result: usize,
    selected: Option<NpcSelection>,
}

#[derive(Clone, Copy)]
struct NpcSelection {
    map_id: i32,
    object_id: Option<i32>,
    x: f32,
    y: f32,
    since: Instant,
}

pub(super) struct SearchLayout {
    pub input: HitRect,
    pub clear: Option<HitRect>,
    pub list: Option<HitRect>,
    pub results: Vec<(HitRect, i32)>,
    first_result: usize,
    total_results: usize,
}

impl NpcSearch {
    pub fn blur(&mut self) -> bool {
        self.key_text_for_ime_dedup = None;
        std::mem::take(&mut self.focused)
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.caret = 0;
        self.selected = None;
        self.reset_results();
    }

    pub fn edit(&mut self, text: &str) {
        super::text_input::insert_text(&mut self.query, &mut self.caret, text, MAX_MAP_LABEL_CHARS);
        self.reset_results();
    }

    pub fn backspace(&mut self) {
        super::text_input::backspace(&mut self.query, &mut self.caret);
        self.reset_results();
    }

    pub fn move_caret(&mut self, right: bool) {
        self.caret = if right {
            super::text_input::move_right(&self.query, self.caret)
        } else {
            super::text_input::move_left(&self.query, self.caret)
        };
    }

    pub fn click_caret(&mut self, font: &Font, x: f32, input: HitRect) {
        let width = input.width
            - if !self.query.is_empty() || self.selected.is_some() {
                23.0
            } else {
                10.0
            };
        let start = super::text_input::visible_start(
            font,
            &self.query,
            self.caret,
            SEARCH_TEXT_SIZE,
            width,
        );
        self.caret = super::text_input::caret_at_x(
            font,
            &self.query,
            start,
            x - input.x - 4.0,
            SEARCH_TEXT_SIZE,
        );
    }

    fn reset_results(&mut self) {
        self.first_result = 0;
        self.active_result = 0;
    }

    fn matching_npcs<'a>(&self, markers: &[Marker<'a>]) -> Vec<(i32, &'a str)> {
        if !self.focused {
            return Vec::new();
        }
        let query = self.query.trim().to_lowercase();
        let mut matches: Vec<_> = markers
            .iter()
            .filter(|marker| marker.kind == MarkerKind::Npc)
            .filter_map(|marker| {
                let object_id = marker.npc_object_id?;
                let name = marker.name?.trim();
                let key = name.to_lowercase();
                (!name.is_empty() && key.contains(&query))
                    .then(|| (!key.starts_with(&query), key, object_id, name))
            })
            .collect();
        matches.sort_unstable();
        matches
            .into_iter()
            .map(|(_, _, object_id, name)| (object_id, name))
            .collect()
    }

    pub fn select(&mut self, map_id: i32, object_id: i32, x: f32, y: f32, now: Instant) {
        self.reset_results();
        self.selected = Some(NpcSelection {
            map_id,
            object_id: Some(object_id),
            x,
            y,
            since: now,
        });
        self.blur();
    }

    pub fn update_selected_position(&mut self, map_id: i32, object_id: i32, x: f32, y: f32) {
        if let Some(selection) = self.selected.as_mut()
            && selection.map_id == map_id
            && selection.object_id == Some(object_id)
            && x.is_finite()
            && y.is_finite()
        {
            selection.x = x;
            selection.y = y;
        }
    }

    pub fn selected_object_id(&self, map_id: i32) -> Option<i32> {
        self.selected
            .filter(|selection| selection.map_id == map_id)
            .and_then(|selection| selection.object_id)
    }

    pub fn scene_replaced(&mut self, map_changed: bool) {
        self.blur();
        self.layout = None;
        if map_changed {
            self.clear();
            return;
        }
        if let Some(selection) = self.selected.as_mut() {
            selection.object_id = None;
        }
    }

    fn selected_position(
        &self,
        map_id: i32,
        markers: &[Marker<'_>],
    ) -> Option<(f32, f32, Instant)> {
        let selection = self
            .selected
            .filter(|selection| selection.map_id == map_id)?;
        let marker = markers.iter().find(|marker| {
            marker.kind == MarkerKind::Npc
                && selection.object_id.is_some()
                && marker.npc_object_id == selection.object_id
                && marker.x.is_finite()
                && marker.y.is_finite()
        });
        Some(
            marker.map_or((selection.x, selection.y, selection.since), |marker| {
                (marker.x, marker.y, selection.since)
            }),
        )
    }

    pub fn active_object_id(&self) -> Option<i32> {
        let layout = self.layout.as_ref()?;
        let last = layout.results.len().checked_sub(1)?;
        let row = self.active_result.saturating_sub(layout.first_result);
        Some(layout.results[row.min(last)].1)
    }

    pub fn move_result(&mut self, direction: isize) {
        let Some(layout) = self
            .layout
            .as_ref()
            .filter(|layout| !layout.results.is_empty())
        else {
            return;
        };
        let visible = layout.results.len();
        let first = layout.first_result;
        let active = self.active_result.clamp(first, first + visible - 1);
        self.active_result = active
            .saturating_add_signed(direction)
            .min(layout.total_results - 1);
        self.first_result = first.clamp(
            (self.active_result + 1).saturating_sub(visible),
            self.active_result,
        );
    }

    pub fn scroll(&mut self, x: f32, y: f32, direction: isize) -> bool {
        let Some(layout) = self
            .layout
            .as_ref()
            .filter(|layout| layout.list.is_some_and(|list| list.contains(x, y)))
        else {
            return false;
        };
        let visible = layout.results.len();
        if visible > 0 {
            self.first_result = layout
                .first_result
                .saturating_add_signed(direction)
                .min(layout.total_results - visible);
            self.active_result = self
                .active_result
                .clamp(self.first_result, self.first_result + visible - 1);
        }
        true
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct NpcHitRegion {
    pub bounds: HitRect,
    pub name: String,
}

pub(super) struct Tooltip {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WorldViewport {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone)]
struct SpriteImage {
    pixels: Arc<[u8]>,
    width: u32,
    height: u32,
    origin_x: f32,
    origin_y: f32,
}

#[derive(Clone, Copy)]
struct MapPortal {
    x: f32,
    y: f32,
}

/// Static minimap content and metadata decoded from one `Map/<map>.img` node.
pub(super) struct MiniMapData {
    pub map_id: i32,
    pub center_x: f32,
    pub center_y: f32,
    pub magnification: u8,
    pub hidden: bool,
    has_map: bool,
    map_mark: Option<SpriteImage>,
    canvas: SpriteImage,
    portals: Vec<MapPortal>,
    marker_icons: Vec<(MarkerKind, SpriteImage)>,
    portal_icon: SpriteImage,
    npc_selection_pin: Option<SpriteImage>,
}

#[derive(Clone)]
struct CollapsedFrameArt {
    west: SpriteImage,
    center: SpriteImage,
    east: SpriteImage,
}

/// UI art shared by all map minimaps. Decode NX bitmaps once, then reuse their
/// BGRA buffers whenever moving actors force the panel to refresh.
pub(super) struct UiAssets {
    collapsed: CollapsedFrameArt,
    title: SpriteImage,
    min_normal: SpriteImage,
    min_disabled: SpriteImage,
    max_normal: SpriteImage,
    max_disabled: SpriteImage,
    map: SpriteImage,
}

impl UiAssets {
    pub fn load(archive: &NxArchive) -> Result<Self, String> {
        let ui_root = archive.root();
        // UI.nx is the v83 archive, where the authored minimap pieces live
        // directly under UIWindow.img rather than the newer UIWindow2 tree.
        let minimap_path = "UIWindow.img/MiniMap";
        let minimap_ui = required(&ui_root, minimap_path)?;
        let collapsed_root = required(&minimap_ui, "Min")?;
        let collapsed = CollapsedFrameArt {
            west: load_ui_image(archive, &collapsed_root, minimap_path, "w", "Min/w")?,
            center: load_ui_image(archive, &collapsed_root, minimap_path, "c", "Min/c")?,
            east: load_ui_image(archive, &collapsed_root, minimap_path, "e", "Min/e")?,
        };
        let map_root = required(&minimap_ui, "BtMap")?;
        let min_normal = load_minimap_button(archive, minimap_path, "BtMin/normal/0", false)?;
        let min_disabled = load_minimap_button(archive, minimap_path, "BtMin/disabled/0", true)?;
        let max_normal = load_minimap_button(archive, minimap_path, "BtMax/normal/0", false)?;
        let max_disabled = load_minimap_button(archive, minimap_path, "BtMax/disabled/0", true)?;
        let map = load_ui_image(
            archive,
            &required(&map_root, "normal")?,
            minimap_path,
            "0",
            "BtMap/normal/0",
        )?;
        Ok(Self {
            title: load_ui_image(archive, &minimap_ui, minimap_path, "title", "title")?,
            collapsed,
            min_normal,
            min_disabled,
            max_normal,
            max_disabled,
            map,
        })
    }
}

impl MiniMapData {
    /// Loads a map's `miniMap` canvas, transform, portal positions, and minimap
    /// marker art. Maps without a canvas still get the collapsed map-name bar.
    pub fn load(map_archive: &NxArchive, map_id: i32) -> Result<Option<Self>, String> {
        if !(0..=MAX_MAP_ID).contains(&map_id) {
            return Err(format!("minimap map id {map_id} is outside the v83 range"));
        }
        let map_path = format!("Map/Map{}/{map_id:09}.img", map_id / 100_000_000);
        let map_info = required(&map_archive.root(), &map_path)?;
        let info = required(&map_info, "info")?;
        let hidden = integer_child(&info, "hideMinimap").unwrap_or(0) != 0;
        let (content_map_id, map) = super::resolve_linked_map_node(map_archive, map_id)?;
        let content_map_path = format!(
            "Map/Map{}/{content_map_id:09}.img",
            content_map_id / 100_000_000
        );
        let Some(mini_map) = optional_child(&map, "miniMap")? else {
            let empty_image = SpriteImage {
                pixels: Arc::from(vec![0_u8; 4]),
                width: 1,
                height: 1,
                origin_x: 0.0,
                origin_y: 0.0,
            };
            return Ok(Some(Self {
                map_id,
                center_x: 0.0,
                center_y: 0.0,
                magnification: 0,
                hidden,
                has_map: false,
                map_mark: None,
                canvas: empty_image.clone(),
                portals: Vec::new(),
                marker_icons: Vec::new(),
                portal_icon: empty_image,
                npc_selection_pin: None,
            }));
        };
        let _width = integer_child(&mini_map, "width")
            .filter(|value| *value > 0)
            .ok_or_else(|| format!("{content_map_path}/miniMap has no positive width"))?;
        let _height = integer_child(&mini_map, "height")
            .filter(|value| *value > 0)
            .ok_or_else(|| format!("{content_map_path}/miniMap has no positive height"))?;
        let center_x = integer_child(&mini_map, "centerX")
            .ok_or_else(|| format!("{content_map_path}/miniMap has no centerX"))?;
        let center_y = integer_child(&mini_map, "centerY")
            .ok_or_else(|| format!("{content_map_path}/miniMap has no centerY"))?;
        let magnification = integer_child(&mini_map, "mag")
            .filter(|value| (0..=12).contains(value))
            .ok_or_else(|| format!("{content_map_path}/miniMap has an invalid magnification"))?
            as u8;
        let canvas_node = required(&mini_map, "canvas")?;
        let canvas = sprite_image(
            map_archive,
            &canvas_node,
            &format!("{content_map_path}/miniMap/canvas"),
            MAX_MAP_BITMAP_SIDE,
        )?;
        if canvas.width == 0 || canvas.height == 0 {
            return Err(format!(
                "{content_map_path}/miniMap/canvas has empty dimensions"
            ));
        }

        let portals = load_portals(&map, &content_map_path)?;
        let marker_root = required(&map_archive.root(), "MapHelper.img/minimap")?;
        let marker_icons = [
            (MarkerKind::Player, "user"),
            (MarkerKind::Npc, "npc"),
            // C++ renders current mob animation frames. `match` is the compact
            // NX fallback when a caller does not supply a mob frame.
            (MarkerKind::Mob, "match"),
            (MarkerKind::OtherPlayer, "another"),
        ]
        .into_iter()
        .map(|(kind, name)| {
            let node = required(&marker_root, name)?;
            Ok((
                kind,
                sprite_image(
                    map_archive,
                    &node,
                    &format!("MapHelper.img/minimap/{name}"),
                    MAX_UI_BITMAP_SIDE,
                )?,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
        let portal_node = required(&marker_root, "portal")?;
        let portal_icon = sprite_image(
            map_archive,
            &portal_node,
            "MapHelper.img/minimap/portal",
            MAX_UI_BITMAP_SIDE,
        )?;
        let npc_selection_pin = required(&map_archive.root(), super::world_map::MAP_HELPER_PATH)
            .ok()
            .and_then(|helper| super::world_map::position_pin_frame(&helper))
            .and_then(|pin| {
                sprite_image(map_archive, &pin, "worldMap/curPos", MAX_UI_BITMAP_SIDE).ok()
            });
        let map_mark = string_child(&info, "mapMark")
            .map(|name| {
                map_archive
                    .root()
                    .resolve(&format!("MapHelper.img/mark/{name}"))
                    .map_err(|error| error.to_string())?
                    .map(|node| {
                        sprite_image(
                            map_archive,
                            &node,
                            &format!("MapHelper.img/mark/{name}"),
                            MAX_UI_BITMAP_SIDE,
                        )
                    })
                    .transpose()
            })
            .transpose()?
            .flatten();
        Ok(Some(Self {
            map_id,
            center_x: center_x as f32,
            center_y: center_y as f32,
            magnification,
            hidden,
            has_map: true,
            map_mark,
            canvas,
            portals,
            marker_icons,
            portal_icon,
            npc_selection_pin,
        }))
    }

    pub fn has_map(&self) -> bool {
        self.has_map
    }

    fn map_units_per_pixel(&self) -> f32 {
        2.0_f32.powi(i32::from(self.magnification))
    }

    fn project(&self, x: f32, y: f32, zoom: f32) -> (f32, f32) {
        let units = self.map_units_per_pixel();
        (
            (x + self.center_x) / units * zoom,
            (y + self.center_y) / units * zoom,
        )
    }

    fn icon(&self, kind: MarkerKind) -> &SpriteImage {
        &self
            .marker_icons
            .iter()
            .find(|(candidate, _)| *candidate == kind)
            .expect("all minimap marker kinds are loaded")
            .1
    }
}

/// Renders the minimap using its static NX canvas and live marker inputs.
/// The result is a compact BGRA texture positioned in logical game coordinates;
/// the caller can upload it once per map/UI update and draw it at `(x, y)`.
pub(super) fn render(
    data: &MiniMapData,
    ui_archive: &NxArchive,
    ui_assets: &UiAssets,
    viewport: LogicalSize,
    map_name: &str,
    street_name: &str,
    presentation: Presentation,
    world_viewport: Option<WorldViewport>,
    markers: &[Marker<'_>],
    search: &NpcSearch,
    now: Instant,
    font: &Font,
) -> Result<Panel, String> {
    if !viewport.width.is_finite()
        || !viewport.height.is_finite()
        || viewport.width < 160.0
        || viewport.height < 120.0
        || viewport.width > 4096.0
        || viewport.height > 4096.0
    {
        return Err(format!(
            "minimap viewport has invalid logical dimensions {}x{}",
            viewport.width, viewport.height
        ));
    }
    if markers.len() > MAX_DYNAMIC_MARKERS {
        return Err(format!(
            "minimap received {} markers; maximum is {MAX_DYNAMIC_MARKERS}",
            markers.len()
        ));
    }
    if data.hidden {
        return Err(format!("minimap is hidden on map {}", data.map_id));
    }
    let presentation = if data.has_map {
        presentation
    } else {
        Presentation::Collapsed
    };

    let label: String = map_name.chars().take(MAX_MAP_LABEL_CHARS).collect();
    let street_label: String = street_name.chars().take(MAX_MAP_LABEL_CHARS).collect();
    let label_font = super::ui_foundation::bold_font().unwrap_or(font);
    let name_width = measure_text(label_font, &label, MAP_LABEL_SIZE).max(measure_text(
        label_font,
        &street_label,
        MAP_LABEL_SIZE,
    ));
    let (button_min, button_max, min_action, max_action) = match presentation {
        Presentation::Collapsed => (
            &ui_assets.min_disabled,
            if data.has_map {
                &ui_assets.max_normal
            } else {
                &ui_assets.max_disabled
            },
            None,
            data.has_map.then_some(HitAction::Expand),
        ),
        Presentation::Normal => (
            &ui_assets.min_normal,
            &ui_assets.max_normal,
            Some(HitAction::Collapse),
            Some(HitAction::Expand),
        ),
        Presentation::Expanded => (
            &ui_assets.min_normal,
            &ui_assets.max_disabled,
            Some(HitAction::Collapse),
            None,
        ),
    };
    let button_map = &ui_assets.map;

    let x = DEFAULT_X.min((viewport.width - 8.0).max(0.0));
    let y = DEFAULT_Y.min((viewport.height - 8.0).max(0.0));
    let mut hit_regions = Vec::new();
    let mut npc_hit_regions = Vec::new();
    let mut search_layout = None;
    let (panel_width, panel_height, pixels) = match presentation {
        Presentation::Collapsed => {
            let collapsed_name_width = measure_text(label_font, &label, 11.0);
            let desired_width = if data.has_map {
                149.0
            } else {
                (collapsed_name_width
                    + button_min.width as f32
                    + button_max.width as f32
                    + button_map.width as f32
                    + 20.0)
                    .max(149.0)
            };
            let width = desired_width.min(viewport.width - x).max(1.0);
            let mut canvas = Canvas::new(width as u32, 20)?;
            draw_collapsed_frame(&mut canvas, &ui_assets.collapsed, width);
            if data.has_map {
                canvas.draw_image(
                    &ui_assets.title,
                    9.0,
                    8.0,
                    ui_assets.title.width as f32,
                    ui_assets.title.height as f32,
                    false,
                );
            } else {
                canvas.draw_text_outlined(
                    label_font,
                    &label,
                    9.0,
                    3.0,
                    11.0,
                    [255, 255, 255],
                    MAP_LABEL_OUTLINE,
                    width
                        - button_min.width as f32
                        - button_max.width as f32
                        - button_map.width as f32
                        - 25.0,
                );
            }
            draw_header_buttons(
                &mut canvas,
                button_min,
                button_max,
                button_map,
                4.0,
                x,
                y,
                min_action,
                max_action,
                &mut hit_regions,
            );
            (width as u32, 20, canvas.into_pixels())
        }
        Presentation::Normal | Presentation::Expanded => {
            if !data.has_map {
                return Err(format!("minimap map {} has no canvas", data.map_id));
            }
            let expanded = presentation == Presentation::Expanded;
            let canvas_y = if expanded { 70.0 } else { 30.0 };
            let map_height = data.canvas.height as f32;
            let map_width = data.canvas.width as f32;
            let available_width = (viewport.width - x - 16.0).max(64.0);
            let available_height = (viewport.height - y - canvas_y - 7.0).max(64.0);
            let base_zoom = if expanded { DEFAULT_MAP_ZOOM } else { 1.0 };
            let zoom = base_zoom
                .min(available_width / map_width.max(1.0))
                .min(available_height / map_height.max(1.0))
                .max(0.1);
            let zoomed_width = (map_width * zoom).ceil().max(1.0);
            let zoomed_height = (map_height * zoom).ceil().max(1.0);
            let search_width = SEARCH_WIDTH.min((viewport.width - 118.0).max(54.0));
            let text_width = if expanded {
                name_width + EXPANDED_LABEL_X + EXPANDED_LABEL_RIGHT_INSET + search_width + 8.0
            } else {
                0.0
            };
            let width = (zoomed_width + 20.0)
                .max(text_width)
                .max(178.0)
                .ceil()
                .min(viewport.width - x)
                .floor();
            let search_rows = (((viewport.height - y - SEARCH_LIST_TOP - 16.0) / SEARCH_ROW_HEIGHT)
                as usize)
                .clamp(1, SEARCH_VISIBLE_ROWS);
            let search_height = if expanded && search.focused {
                SEARCH_LIST_TOP + search_rows as f32 * SEARCH_ROW_HEIGHT + 16.0
            } else {
                0.0
            };
            let height = (zoomed_height + canvas_y + 14.0)
                .max(search_height)
                .min(viewport.height - y)
                .max(1.0);
            let mut canvas = Canvas::new(width as u32, height as u32)?;
            let control_left = width
                - 8.0
                - button_map.width as f32
                - 1.0
                - button_max.width as f32
                - 1.0
                - button_min.width as f32;
            let title_width = (control_left - 12.0).max(1.0);
            super::ui_dialog::NxDialog::new(
                &mut canvas.pixels,
                width as usize,
                height as usize,
                ui_archive,
            )
            .window_chrome(
                super::ui_foundation::UiRect::new(0.0, 0.0, width, height),
                font,
                "Mini Map",
                super::ui_foundation::UiRect::new(8.0, 5.0, title_width, 12.0),
            )?;
            for row in canvas_y as usize..height as usize - 14 {
                for column in 6..width as usize - 6 {
                    let index = (row * width as usize + column) * 4;
                    canvas.pixels[index..index + 4].copy_from_slice(&[75, 65, 65, 255]);
                }
            }
            if expanded && let Some(map_mark) = data.map_mark.as_ref() {
                canvas.draw_image(
                    map_mark,
                    7.0,
                    30.0,
                    map_mark.width as f32,
                    map_mark.height as f32,
                    false,
                );
            }
            canvas.draw_image(
                &data.canvas,
                ((width - zoomed_width) * 0.5).round(),
                canvas_y,
                zoomed_width,
                zoomed_height,
                false,
            );
            if let Some(world_viewport) = world_viewport {
                let (left, top) = data.project(world_viewport.left, world_viewport.top, zoom);
                let (right, bottom) = data.project(
                    world_viewport.left + world_viewport.width,
                    world_viewport.top + world_viewport.height,
                    zoom,
                );
                canvas.draw_outline_clipped(
                    (width - zoomed_width) * 0.5 + left,
                    canvas_y + top,
                    right - left,
                    bottom - top,
                    (width - zoomed_width) * 0.5,
                    canvas_y,
                    (width - zoomed_width) * 0.5 + zoomed_width,
                    canvas_y + zoomed_height,
                    [0, 255, 255, 220],
                );
            }
            for portal in &data.portals {
                let (map_x, map_y) = data.project(portal.x, portal.y, zoom);
                if map_x < 0.0 || map_y < 0.0 || map_x >= zoomed_width || map_y >= zoomed_height {
                    continue;
                }
                canvas.draw_image(
                    &data.portal_icon,
                    (width - zoomed_width) * 0.5 + map_x - data.portal_icon.width as f32 * 0.5,
                    // World positions anchor at the feet/base, as they do for
                    // actor markers and the full-size portal animation.
                    canvas_y + map_y - data.portal_icon.height as f32,
                    data.portal_icon.width as f32,
                    data.portal_icon.height as f32,
                    false,
                );
            }
            let selected = search.selected_position(data.map_id, markers);
            let selected_dot = selected.map(|(world_x, world_y, since)| {
                let (map_x, map_y) = data.project(world_x, world_y, zoom);
                (
                    (width - zoomed_width) * 0.5 + map_x.clamp(0.0, zoomed_width - 1.0),
                    canvas_y + map_y.clamp(0.0, zoomed_height - 1.0),
                    since,
                )
            });
            for marker in markers {
                if !marker.x.is_finite() || !marker.y.is_finite() {
                    continue;
                }
                let (map_x, map_y) = data.project(marker.x, marker.y, zoom);
                let npc_name = marker.name.map(str::trim).filter(|name| !name.is_empty());
                let is_selected = search.selected.is_some_and(|selection| {
                    selection.map_id == data.map_id
                        && selection.object_id.is_some()
                        && marker.kind == MarkerKind::Npc
                        && marker.npc_object_id == selection.object_id
                });
                let map_left = (width - zoomed_width) * 0.5;
                if map_x < 0.0 || map_y < 0.0 || map_x >= zoomed_width || map_y >= zoomed_height {
                    continue;
                }
                let anchor_x = map_left + map_x;
                let anchor_y = canvas_y + map_y;
                if let Some(sprite) = marker.sprite {
                    validate_marker_sprite(sprite)?;
                    let marker_scale = match marker.kind {
                        MarkerKind::Player | MarkerKind::OtherPlayer => 0.16 * zoom,
                        MarkerKind::Npc => 0.14 * zoom,
                        MarkerKind::Mob => 0.12 * zoom,
                    };
                    canvas.draw_pixels(
                        sprite.pixels,
                        sprite.width,
                        sprite.height,
                        anchor_x - sprite.origin_x * marker_scale,
                        anchor_y - sprite.origin_y * marker_scale,
                        sprite.width as f32 * marker_scale,
                        sprite.height as f32 * marker_scale,
                        marker.facing_left,
                    );
                } else {
                    let icon = data.icon(marker.kind);
                    let icon_x = anchor_x - icon.width as f32 * 0.5;
                    let icon_y = anchor_y - icon.height as f32;
                    if !is_selected {
                        canvas.draw_image(
                            icon,
                            icon_x,
                            icon_y,
                            icon.width as f32,
                            icon.height as f32,
                            false,
                        );
                    }
                    if marker.kind == MarkerKind::Npc
                        && let Some(name) = npc_name
                    {
                        let padding = 2.0;
                        npc_hit_regions.push(NpcHitRegion {
                            bounds: HitRect {
                                x: x + icon_x - padding,
                                y: y + icon_y - padding,
                                width: icon.width as f32 + padding * 2.0,
                                height: icon.height as f32 + padding * 2.0,
                            },
                            name: name.chars().take(MAX_MAP_LABEL_CHARS).collect(),
                        });
                    }
                }
            }
            if let Some((anchor_x, anchor_y, since)) = selected_dot {
                let bright = (now.saturating_duration_since(since).as_millis() / 400) % 2 == 0;
                draw_selected_npc(
                    &mut canvas,
                    anchor_x,
                    anchor_y,
                    bright,
                    data.npc_selection_pin.as_ref(),
                );
            }
            if expanded {
                let search_left = width - EXPANDED_LABEL_RIGHT_INSET - search_width;
                let label_width = (search_left - EXPANDED_LABEL_X - 8.0).max(1.0);
                let label = super::ui_foundation::ellipsize(
                    label_font,
                    &label,
                    MAP_LABEL_SIZE,
                    label_width,
                );
                let street_label = super::ui_foundation::ellipsize(
                    label_font,
                    &street_label,
                    MAP_LABEL_SIZE,
                    label_width,
                );
                canvas.draw_text_outlined(
                    label_font,
                    &label,
                    EXPANDED_LABEL_X,
                    27.0,
                    MAP_LABEL_SIZE,
                    [255, 255, 255],
                    MAP_LABEL_OUTLINE,
                    label_width,
                );
                canvas.draw_text_outlined(
                    label_font,
                    &street_label,
                    EXPANDED_LABEL_X,
                    41.0,
                    MAP_LABEL_SIZE,
                    [255, 255, 255],
                    MAP_LABEL_OUTLINE,
                    label_width,
                );
                let input = HitRect {
                    x: x + search_left,
                    y: y + SEARCH_TOP,
                    width: search_width,
                    height: SEARCH_HEIGHT,
                };
                search_layout = Some(draw_npc_search(
                    &mut canvas,
                    font,
                    input,
                    search,
                    &search.matching_npcs(markers),
                    search_rows,
                ));
            }
            draw_header_buttons(
                &mut canvas,
                button_min,
                button_max,
                button_map,
                6.0,
                x,
                y,
                min_action,
                max_action,
                &mut hit_regions,
            );
            (width as u32, height as u32, canvas.into_pixels())
        }
    };

    Ok(Panel {
        x,
        y,
        width: panel_width,
        height: panel_height,
        pixels,
        hit_regions,
        npc_hit_regions,
        search: search_layout,
    })
}

fn draw_selected_npc(canvas: &mut Canvas, x: f32, y: f32, bright: bool, pin: Option<&SpriteImage>) {
    if let Some(pin) = pin {
        canvas.draw_image(
            pin,
            (x - pin.origin_x * NPC_PIN_SCALE).round(),
            (y - pin.origin_y * NPC_PIN_SCALE).round(),
            (pin.width as f32 * NPC_PIN_SCALE).round(),
            (pin.height as f32 * NPC_PIN_SCALE).round(),
            false,
        );
    }
    let x = x.round();
    let y = y.round() - 3.0;
    let (rim, center) = if bright {
        ([239, 227, 255, 255], [151, 49, 255, 255])
    } else {
        ([113, 69, 150, 255], [117, 45, 181, 255])
    };
    canvas.fill_rect(x - 4.0, y - 4.0, 9.0, 9.0, [46, 20, 57, 255]);
    canvas.fill_rect(x - 3.0, y - 3.0, 7.0, 7.0, rim);
    canvas.fill_rect(x - 2.0, y - 2.0, 5.0, 5.0, center);
}

fn draw_npc_search(
    canvas: &mut Canvas,
    font: &Font,
    input: HitRect,
    search: &NpcSearch,
    matches: &[(i32, &str)],
    visible_rows: usize,
) -> SearchLayout {
    const BORDER: [u8; 4] = [90, 80, 71, 255];
    const SURFACE: [u8; 4] = [244, 246, 247, 255];
    const TEXT: [u8; 3] = [30, 24, 18];
    const MUTED: [u8; 3] = [118, 105, 88];

    let x = input.x;
    let y = input.y;
    let width = input.width;
    let height = input.height;
    let has_clear = !search.query.is_empty() || search.selected.is_some();
    let clear = has_clear.then_some(HitRect {
        x: x + width - 17.0,
        y: y + 1.0,
        width: 16.0,
        height: height - 2.0,
    });
    let border = if search.focused {
        [136, 101, 62, 255]
    } else {
        BORDER
    };
    canvas.fill_rect(x, y, width, height, border);
    canvas.fill_rect(x + 1.0, y + 1.0, width - 2.0, height - 2.0, SURFACE);

    let text_width = width - if has_clear { 23.0 } else { 10.0 };
    let text_top = y + 3.0;
    if search.focused && !search.query.is_empty() {
        let start = super::text_input::visible_start(
            font,
            &search.query,
            search.caret,
            SEARCH_TEXT_SIZE,
            text_width,
        );
        let query = &search.query[start..];
        canvas.draw_text(
            font,
            query,
            x + 4.0,
            text_top,
            SEARCH_TEXT_SIZE,
            TEXT,
            text_width,
        );
        let caret = super::text_input::clamp_cursor(&search.query, search.caret);
        let caret_x =
            x + 4.0 + measure_text(font, &search.query[start..caret], SEARCH_TEXT_SIZE).ceil();
        canvas.fill_rect(caret_x, y + 4.0, 1.0, 12.0, BORDER);
    } else {
        let (label, color) = if search.query.is_empty() {
            ("Search NPCs", MUTED)
        } else {
            (search.query.as_str(), TEXT)
        };
        let label = super::ui_foundation::ellipsize(font, label, SEARCH_TEXT_SIZE, text_width);
        canvas.draw_text(
            font,
            &label,
            x + 4.0,
            text_top,
            SEARCH_TEXT_SIZE,
            color,
            text_width,
        );
        if search.focused {
            canvas.fill_rect(x + 3.0, y + 4.0, 1.0, 12.0, BORDER);
        }
    }
    if let Some(clear) = clear {
        canvas.draw_text(
            font,
            "×",
            clear.x + 4.0,
            text_top,
            SEARCH_TEXT_SIZE,
            MUTED,
            12.0,
        );
    }

    let mut layout = SearchLayout {
        input,
        clear,
        list: None,
        results: Vec::new(),
        first_result: search
            .first_result
            .min(matches.len().saturating_sub(visible_rows)),
        total_results: matches.len(),
    };
    if !search.focused {
        return layout;
    }
    let list_top = y + SEARCH_LIST_TOP - SEARCH_TOP;
    let count = matches.len().min(visible_rows);
    let list_height = count.max(1) as f32 * SEARCH_ROW_HEIGHT + 2.0;
    layout.list = Some(HitRect {
        x,
        y: list_top,
        width,
        height: list_height,
    });
    canvas.fill_rect(x, list_top, width, list_height, BORDER);
    canvas.fill_rect(
        x + 1.0,
        list_top + 1.0,
        width - 2.0,
        list_height - 2.0,
        SURFACE,
    );
    if matches.is_empty() {
        let message = if search.query.trim().is_empty() {
            "No NPCs here"
        } else {
            "No NPCs found"
        };
        let message =
            super::ui_foundation::ellipsize(font, message, SEARCH_TEXT_SIZE, width - 10.0);
        canvas.draw_text(
            font,
            &message,
            x + 5.0,
            list_top + 3.0,
            SEARCH_TEXT_SIZE,
            MUTED,
            width - 10.0,
        );
        return layout;
    }

    let scrollable = matches.len() > count;
    let row_width = width - if scrollable { 6.0 } else { 2.0 };
    let first = layout.first_result;
    let active = search.active_result.clamp(first, first + count - 1);
    for (row, &(object_id, name)) in matches[first..first + count].iter().enumerate() {
        let row_y = list_top + 1.0 + row as f32 * SEARCH_ROW_HEIGHT;
        if first + row == active {
            canvas.fill_rect(
                x + 1.0,
                row_y,
                row_width,
                SEARCH_ROW_HEIGHT,
                [228, 215, 196, 255],
            );
        }
        let available = row_width - 9.0;
        let label = super::ui_foundation::ellipsize(font, name, SEARCH_TEXT_SIZE, available);
        canvas.draw_text(
            font,
            &label,
            x + 5.0,
            row_y + 2.0,
            SEARCH_TEXT_SIZE,
            TEXT,
            available,
        );
        layout.results.push((
            HitRect {
                x: x + 1.0,
                y: row_y,
                width: row_width,
                height: SEARCH_ROW_HEIGHT,
            },
            object_id,
        ));
    }
    if scrollable {
        let track_x = x + width - 5.0;
        let track_height = list_height - 2.0;
        let thumb = (track_height * count as f32 / matches.len() as f32)
            .round()
            .max(8.0);
        let offset = (track_height - thumb) * first as f32 / (matches.len() - count) as f32;
        canvas.fill_rect(
            track_x,
            list_top + 1.0,
            4.0,
            track_height,
            [229, 230, 231, 255],
        );
        canvas.fill_rect(
            track_x,
            list_top + 1.0 + offset.round(),
            4.0,
            thumb,
            [170, 155, 138, 255],
        );
    }
    layout
}

pub(super) fn render_npc_tooltip(name: &str, font: &Font) -> Result<Tooltip, String> {
    let label: String = name.chars().take(MAX_MAP_LABEL_CHARS).collect();
    let width =
        (measure_text(font, &label, NPC_TOOLTIP_SIZE).ceil() + 14.0).clamp(28.0, 360.0) as u32;
    let height = 24_u32;
    let mut canvas = Canvas::new(width, height)?;
    canvas.fill_rect(0.0, 0.0, width as f32, height as f32, [219, 241, 248, 245]);
    canvas.draw_outline_clipped(
        0.0,
        0.0,
        width as f32 - 1.0,
        height as f32 - 1.0,
        0.0,
        0.0,
        width as f32,
        height as f32,
        [44, 60, 74, 255],
    );
    canvas.draw_text(
        font,
        &label,
        7.0,
        3.0,
        NPC_TOOLTIP_SIZE,
        [36, 31, 25],
        width as f32 - 14.0,
    );
    Ok(Tooltip {
        width,
        height,
        pixels: canvas.into_pixels(),
    })
}

pub(super) fn npc_tooltip_position(
    target: HitRect,
    tooltip_width: u32,
    tooltip_height: u32,
    viewport: LogicalSize,
) -> (f32, f32) {
    let width = tooltip_width as f32;
    let height = tooltip_height as f32;
    let mut x = target.x + target.width + 4.0;
    if x + width + 2.0 > viewport.width {
        x = target.x - width - 4.0;
    }
    let mut y = target.y + (target.height - height) * 0.5;
    x = x.clamp(2.0, (viewport.width - width - 2.0).max(2.0));
    y = y.clamp(2.0, (viewport.height - height - 2.0).max(2.0));
    (x, y)
}

fn load_portals(map: &NxNode, map_path: &str) -> Result<Vec<MapPortal>, String> {
    let Some(portal_node) = optional_child(map, "portal")? else {
        return Ok(Vec::new());
    };
    let mut portals = Vec::new();
    for portal in portal_node.children().map_err(|error| error.to_string())? {
        if portals.len() >= MAX_PORTALS {
            return Err(format!(
                "{map_path}/portal exceeds the {MAX_PORTALS}-entry minimap limit"
            ));
        }
        if integer_child(&portal, "pt") != Some(2) {
            continue;
        }
        let (Some(x), Some(y)) = (integer_child(&portal, "x"), integer_child(&portal, "y")) else {
            continue;
        };
        portals.push(MapPortal {
            x: x as f32,
            y: y as f32,
        });
    }
    Ok(portals)
}

fn load_ui_image(
    archive: &NxArchive,
    root: &NxNode,
    minimap_path: &str,
    child_path: &str,
    label: &str,
) -> Result<SpriteImage, String> {
    sprite_image(
        archive,
        &required(root, child_path)?,
        &format!("{minimap_path}/{label}"),
        MAX_UI_BITMAP_SIDE,
    )
}

/// The v83 minimap sheet does not contain the newer zoom buttons. Reuse the
/// matching v83 Basic controls so the retained zoom interactions stay NX-backed.
fn load_minimap_button(
    archive: &NxArchive,
    minimap_path: &str,
    path: &str,
    disabled: bool,
) -> Result<SpriteImage, String> {
    let full_path = format!("{minimap_path}/{path}");
    if let Some(node) = super::resolve_ui_path(&archive.root(), &full_path)? {
        return sprite_image(archive, &node, &full_path, MAX_UI_BITMAP_SIDE);
    }
    let button = if path.starts_with("BtMax/") {
        "BtMax"
    } else {
        "BtMin"
    };
    let state = if disabled { "disabled" } else { "normal" };
    let fallback_path = format!("Basic.img/{button}/{state}/0");
    let node = super::resolve_ui_path(&archive.root(), &fallback_path)?.ok_or_else(|| {
        format!("missing v83 minimap control {full_path:?} and {fallback_path:?}")
    })?;
    sprite_image(archive, &node, &fallback_path, MAX_UI_BITMAP_SIDE)
}

fn draw_collapsed_frame(canvas: &mut Canvas, frame: &CollapsedFrameArt, width: f32) {
    let left = &frame.west;
    let center = &frame.center;
    let right = &frame.east;
    canvas.draw_image(left, 0.0, 0.0, left.width as f32, left.height as f32, false);
    canvas.tile_image(
        center,
        left.width as f32,
        0.0,
        (width - left.width as f32 - right.width as f32).max(0.0),
        center.height as f32,
    );
    canvas.draw_image(
        right,
        width - right.width as f32,
        0.0,
        right.width as f32,
        right.height as f32,
        false,
    );
}

fn draw_button(
    canvas: &mut Canvas,
    image: &SpriteImage,
    x: f32,
    y: f32,
    panel_x: f32,
    panel_y: f32,
    action: Option<HitAction>,
) -> Option<HitRegion> {
    canvas.draw_image(
        image,
        x - image.origin_x,
        y - image.origin_y,
        image.width as f32,
        image.height as f32,
        false,
    );
    action.map(|action| HitRegion {
        action,
        bounds: HitRect {
            x: panel_x + x - image.origin_x,
            y: panel_y + y - image.origin_y,
            width: image.width as f32,
            height: image.height as f32,
        },
    })
}

#[allow(clippy::too_many_arguments)]
fn draw_header_buttons(
    canvas: &mut Canvas,
    button_min: &SpriteImage,
    button_max: &SpriteImage,
    button_map: &SpriteImage,
    y: f32,
    panel_x: f32,
    panel_y: f32,
    min_action: Option<HitAction>,
    max_action: Option<HitAction>,
    hit_regions: &mut Vec<HitRegion>,
) {
    // Match the shared window's eight-pixel right inset and align every
    // control to the same title-bar baseline.
    let map_x = canvas.width as f32 - 8.0 - button_map.width as f32;
    let max_x = map_x - 1.0 - button_max.width as f32;
    let min_x = max_x - 1.0 - button_min.width as f32;
    if let Some(hit) = draw_button(canvas, button_min, min_x, y, panel_x, panel_y, min_action) {
        hit_regions.push(hit);
    }
    if let Some(hit) = draw_button(canvas, button_max, max_x, y, panel_x, panel_y, max_action) {
        hit_regions.push(hit);
    }
    if let Some(hit) = draw_button(
        canvas,
        button_map,
        map_x,
        y,
        panel_x,
        panel_y,
        Some(HitAction::OpenWorldMap),
    ) {
        hit_regions.push(hit);
    }
}

fn sprite_image(
    archive: &NxArchive,
    node: &NxNode,
    path: &str,
    max_side: u32,
) -> Result<SpriteImage, String> {
    let (bitmap, bitmap_node) = resolve_bitmap(archive, node, path)?;
    let width = u32::from(bitmap.width());
    let height = u32::from(bitmap.height());
    if width == 0 || height == 0 || width > max_side || height > max_side {
        return Err(format!(
            "NX sprite {path:?} has invalid dimensions {width}x{height}"
        ));
    }
    let expected = width as usize * height as usize * 4;
    let pixels = bitmap
        .decode_bgra_shared()
        .map_err(|error| format!("could not decode NX sprite {path:?}: {error}"))?;
    if pixels.len() != expected {
        return Err(format!(
            "NX sprite {path:?} decoded to an invalid pixel length"
        ));
    }
    let origin = vector_child(node, "origin").or_else(|| vector_child(&bitmap_node, "origin"));
    let (origin_x, origin_y) = origin.unwrap_or((0, 0));
    Ok(SpriteImage {
        pixels,
        width,
        height,
        origin_x: origin_x as f32,
        origin_y: origin_y as f32,
    })
}

fn resolve_bitmap(
    archive: &NxArchive,
    node: &NxNode,
    path: &str,
) -> Result<(Bitmap, NxNode), String> {
    if let Some(bitmap) = node.bitmap().map_err(|error| error.to_string())? {
        return Ok((bitmap, node.clone()));
    }
    let source = node
        .child("source")
        .map_err(|error| error.to_string())?
        .and_then(|node| string_value(&node))
        .ok_or_else(|| format!("NX node {path:?} is not a bitmap and has no source"))?;
    let source = source
        .split_once('/')
        .map_or(source.as_str(), |(_, path)| path);
    let source_node = super::resolve_ui_path(&archive.root(), source)?
        .ok_or_else(|| format!("NX bitmap source {source:?} for {path:?} is missing"))?;
    let bitmap = source_node
        .bitmap()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("NX bitmap source {source:?} for {path:?} is not a bitmap"))?;
    Ok((bitmap, source_node))
}

fn required(root: &NxNode, path: &str) -> Result<NxNode, String> {
    super::resolve_ui_path(root, path)?.ok_or_else(|| format!("NX node {path:?} was not found"))
}

fn optional_child(root: &NxNode, path: &str) -> Result<Option<NxNode>, String> {
    root.child(path).map_err(|error| error.to_string())
}

fn integer_child(root: &NxNode, path: &str) -> Option<i32> {
    match root.child(path).ok().flatten()?.value().ok()? {
        NodeValue::Integer(value) => i32::try_from(value).ok(),
        _ => None,
    }
}

fn string_child(root: &NxNode, path: &str) -> Option<String> {
    string_value(&root.child(path).ok().flatten()?)
}

fn string_value(node: &NxNode) -> Option<String> {
    match node.value().ok()? {
        NodeValue::String(value) if !value.is_empty() => Some(value),
        _ => None,
    }
}

fn vector_child(root: &NxNode, path: &str) -> Option<(i32, i32)> {
    match root.child(path).ok().flatten()?.value().ok()? {
        NodeValue::Vector { x, y } => Some((x, y)),
        _ => None,
    }
}

fn validate_marker_sprite(sprite: MarkerSprite<'_>) -> Result<(), String> {
    let expected = (sprite.width as usize)
        .checked_mul(sprite.height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "minimap marker sprite dimensions overflow".to_owned())?;
    if sprite.width == 0
        || sprite.height == 0
        || sprite.width > MAX_CUSTOM_MARKER_SIDE
        || sprite.height > MAX_CUSTOM_MARKER_SIDE
        || expected != sprite.pixels.len()
        || !sprite.origin_x.is_finite()
        || !sprite.origin_y.is_finite()
    {
        return Err("minimap marker sprite has invalid dimensions or pixel data".to_owned());
    }
    Ok(())
}

fn measure_text(font: &Font, text: &str, size: f32) -> f32 {
    let mut width = 0.0;
    let mut previous = None;
    for character in text.chars().take(MAX_MAP_LABEL_CHARS) {
        if let Some(previous) = previous {
            width += font
                .horizontal_kern(previous, character, size)
                .unwrap_or(0.0);
        }
        width += super::rasterize_ui_glyph(font, character, size)
            .0
            .advance_width;
        previous = Some(character);
    }
    width
}

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Result<Self, String> {
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return Err(format!(
                "minimap panel dimensions {width}x{height} are invalid"
            ));
        }
        let length = (width as usize)
            .checked_mul(height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .filter(|length| *length <= 64 * 1024 * 1024)
            .ok_or_else(|| "minimap panel exceeds the 64 MiB render bound".to_owned())?;
        Ok(Self {
            width: width as usize,
            height: height as usize,
            pixels: vec![0; length],
        })
    }

    fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }

    fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: [u8; 4]) {
        if ![x, y, width, height].into_iter().all(f32::is_finite) || width <= 0.0 || height <= 0.0 {
            return;
        }
        let left = x.floor().max(0.0) as usize;
        let top = y.floor().max(0.0) as usize;
        let right = (x + width).ceil().min(self.width as f32).max(0.0) as usize;
        let bottom = (y + height).ceil().min(self.height as f32).max(0.0) as usize;
        for pixel_y in top..bottom {
            for pixel_x in left..right {
                let index = (pixel_y * self.width + pixel_x) * 4;
                blend_bgra(&mut self.pixels[index..index + 4], &color);
            }
        }
    }

    fn draw_image(
        &mut self,
        image: &SpriteImage,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        flip_x: bool,
    ) {
        self.draw_pixels(
            image.pixels.as_ref(),
            image.width,
            image.height,
            x,
            y,
            width,
            height,
            flip_x,
        );
    }

    fn tile_image(&mut self, image: &SpriteImage, x: f32, y: f32, width: f32, height: f32) {
        let area = super::ui_foundation::UiRect::new(x, y, width, height);
        let tile_width = image.width as f32;
        let tile_height = image.height as f32;
        super::ui_dialog::tile_frame_area(area, tile_width, tile_height, |x, y| {
            self.draw_image(image, x, y, tile_width, tile_height, false);
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_outline_clipped(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        clip_left: f32,
        clip_top: f32,
        clip_right: f32,
        clip_bottom: f32,
        color: [u8; 4],
    ) {
        if ![
            x,
            y,
            width,
            height,
            clip_left,
            clip_top,
            clip_right,
            clip_bottom,
        ]
        .into_iter()
        .all(f32::is_finite)
            || width <= 0.0
            || height <= 0.0
            || clip_right <= clip_left
            || clip_bottom <= clip_top
        {
            return;
        }

        let left = x.round() as i32;
        let right = (x + width).round() as i32;
        let top = y.round() as i32;
        let bottom = (y + height).round() as i32;
        let min_x = (clip_left.ceil() as i32).max(0);
        let max_x = (clip_right.floor() as i32).min(self.width as i32);
        let min_y = (clip_top.ceil() as i32).max(0);
        let max_y = (clip_bottom.floor() as i32).min(self.height as i32);

        let mut blend_at = |pixel_x: i32, pixel_y: i32| {
            if pixel_x < min_x || pixel_x >= max_x || pixel_y < min_y || pixel_y >= max_y {
                return;
            }
            let index = (pixel_y as usize * self.width + pixel_x as usize) * 4;
            blend_bgra(&mut self.pixels[index..index + 4], &color);
        };

        if top >= min_y && top < max_y {
            for pixel_x in left.max(min_x)..right.min(max_x) {
                blend_at(pixel_x, top);
            }
        }
        if bottom >= min_y && bottom < max_y {
            for pixel_x in left.max(min_x)..right.min(max_x) {
                blend_at(pixel_x, bottom);
            }
        }
        if left >= min_x && left < max_x {
            for pixel_y in top.max(min_y)..bottom.min(max_y) {
                blend_at(left, pixel_y);
            }
        }
        if right >= min_x && right < max_x {
            for pixel_y in top.max(min_y)..bottom.min(max_y) {
                blend_at(right, pixel_y);
            }
        }
    }

    fn draw_pixels(
        &mut self,
        source_pixels: &[u8],
        source_width: u32,
        source_height: u32,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        flip_x: bool,
    ) {
        if !x.is_finite()
            || !y.is_finite()
            || !width.is_finite()
            || !height.is_finite()
            || source_width == 0
            || source_height == 0
            || source_pixels.len() != source_width as usize * source_height as usize * 4
            || width <= 0.0
            || height <= 0.0
        {
            return;
        }
        let left = x.floor() as i32;
        let top = y.floor() as i32;
        let right = (x + width).ceil() as i32;
        let bottom = (y + height).ceil() as i32;
        let source_width = source_width as usize;
        let source_height = source_height as usize;
        for dest_y in top.max(0)..bottom.min(self.height as i32) {
            let v = ((dest_y as f32 + 0.5 - y) / height).clamp(0.0, 0.999_999);
            let source_y = (v * source_height as f32) as usize;
            for dest_x in left.max(0)..right.min(self.width as i32) {
                let u = ((dest_x as f32 + 0.5 - x) / width).clamp(0.0, 0.999_999);
                let source_x = ((if flip_x { 1.0 - u } else { u }) * source_width as f32)
                    .min(source_width.saturating_sub(1) as f32)
                    as usize;
                let source = (source_y * source_width + source_x) * 4;
                let destination = (dest_y as usize * self.width + dest_x as usize) * 4;
                blend_bgra(
                    &mut self.pixels[destination..destination + 4],
                    &source_pixels[source..source + 4],
                );
            }
        }
    }

    fn draw_text(
        &mut self,
        font: &Font,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: [u8; 3],
        max_width: f32,
    ) {
        let mut pen_x = x;
        let baseline = y.round() as i32 + size.ceil() as i32;
        let mut previous = None;
        for character in text.chars().take(MAX_MAP_LABEL_CHARS) {
            if let Some(previous) = previous {
                pen_x += font
                    .horizontal_kern(previous, character, size)
                    .unwrap_or(0.0);
            }
            let (metrics, coverage) = super::rasterize_ui_glyph(font, character, size);
            let left = pen_x.round() as i32 + metrics.xmin;
            let top = baseline - metrics.ymin - metrics.height as i32;
            for row in 0..metrics.height {
                for column in 0..metrics.width {
                    let pixel_x = left + column as i32;
                    let pixel_y = top + row as i32;
                    if pixel_x < 0
                        || pixel_y < 0
                        || pixel_x >= self.width as i32
                        || pixel_y >= self.height as i32
                    {
                        continue;
                    }
                    let alpha = coverage[row * metrics.width + column];
                    let source = [color[2], color[1], color[0], alpha];
                    let destination = (pixel_y as usize * self.width + pixel_x as usize) * 4;
                    blend_bgra(&mut self.pixels[destination..destination + 4], &source);
                }
            }
            pen_x += metrics.advance_width;
            if pen_x - x > max_width {
                break;
            }
            previous = Some(character);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_outlined(
        &mut self,
        font: &Font,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: [u8; 3],
        outline: [u8; 3],
        max_width: f32,
    ) {
        for (offset_x, offset_y) in [
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 1.0),
        ] {
            self.draw_text(
                font,
                text,
                x + offset_x,
                y + offset_y,
                size,
                outline,
                max_width,
            );
        }
        self.draw_text(font, text, x, y, size, color, max_width);
    }
}

fn blend_bgra(destination: &mut [u8], source: &[u8]) {
    let alpha = u32::from(source[3]);
    if alpha == 0 {
        return;
    }
    let destination_alpha = u32::from(destination[3]);
    let inverse = 255 - alpha;
    let output_alpha = alpha + (destination_alpha * inverse + 127) / 255;
    for channel in 0..3 {
        let premultiplied = u32::from(source[channel]) * alpha
            + (u32::from(destination[channel]) * destination_alpha * inverse + 127) / 255;
        destination[channel] = if output_alpha == 0 {
            0
        } else {
            ((premultiplied + output_alpha / 2) / output_alpha).min(255) as u8
        };
    }
    destination[3] = output_alpha.min(255) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_pin_survives_blur_scene_replacement_and_missing_npc() {
        let now = Instant::now();
        let mut search = NpcSearch::default();
        search.edit("guide");
        search.select(100, 12, 10.0, 20.0, now);
        search.focused = true;
        search.blur();
        search.update_selected_position(100, 12, 15.0, 25.0);
        assert_eq!(search.selected_position(100, &[]), Some((15.0, 25.0, now)));
        assert_eq!(search.selected_position(200, &[]), None);
        search.scene_replaced(false);
        let reused_id = Marker {
            kind: MarkerKind::Npc,
            x: 999.0,
            y: 999.0,
            facing_left: false,
            name: Some("Other NPC"),
            npc_object_id: Some(12),
            sprite: None,
        };
        assert_eq!(
            search.selected_position(100, &[reused_id]),
            Some((15.0, 25.0, now))
        );
        search.clear();
        assert_eq!(search.selected_position(100, &[]), None);
    }

    #[test]
    fn npc_search_clears_when_map_changes() {
        let mut search = NpcSearch::default();
        search.edit("guide");
        search.select(100, 12, 10.0, 20.0, Instant::now());
        search.focused = true;
        search.key_text_for_ime_dedup = Some("guide".into());
        search.first_result = 2;
        search.active_result = 3;

        search.scene_replaced(true);

        assert!(search.query.is_empty());
        assert!(search.selected.is_none());
        assert!(!search.focused);
        assert!(search.layout.is_none());
        assert!(search.key_text_for_ime_dedup.is_none());
        assert_eq!(search.first_result, 0);
        assert_eq!(search.active_result, 0);
    }

    #[test]
    fn npc_search_selects_one_object_when_names_are_shared() {
        let npc = Marker {
            kind: MarkerKind::Npc,
            x: 0.0,
            y: 0.0,
            facing_left: false,
            name: Some("Maple Guide"),
            npc_object_id: Some(12),
            sprite: None,
        };
        let markers = [
            npc,
            Marker {
                npc_object_id: Some(9),
                ..npc
            },
            Marker {
                name: Some("The Maple Guide"),
                npc_object_id: Some(1),
                ..npc
            },
            Marker {
                name: Some("Storekeeper"),
                npc_object_id: Some(2),
                ..npc
            },
            Marker {
                kind: MarkerKind::Mob,
                npc_object_id: Some(3),
                ..npc
            },
        ];
        let mut search = NpcSearch {
            focused: true,
            ..NpcSearch::default()
        };
        search.edit(" mApLe ");
        let matches = search.matching_npcs(&markers);
        assert_eq!(
            matches,
            [
                (9, "Maple Guide"),
                (12, "Maple Guide"),
                (1, "The Maple Guide")
            ]
        );

        let font = Font::from_bytes(
            include_bytes!("../../assets/fonts/Roboto-Regular.ttf").as_slice(),
            fontdue::FontSettings::default(),
        )
        .unwrap();
        let mut canvas = Canvas::new(200, 150).unwrap();
        let input = HitRect {
            x: 20.0,
            y: SEARCH_TOP,
            width: SEARCH_WIDTH,
            height: SEARCH_HEIGHT,
        };
        search.layout = Some(draw_npc_search(
            &mut canvas,
            &font,
            input,
            &search,
            &matches,
            2,
        ));
        search.move_result(1);
        search.select(
            100,
            search.active_object_id().unwrap(),
            0.0,
            0.0,
            Instant::now(),
        );
        assert_eq!(search.selected.unwrap().object_id, Some(12));
        assert_eq!(search.query, " mApLe ");
        assert!(!search.focused);
        search.clear();
        assert!(search.selected.is_none());
        assert!(search.query.is_empty());
    }
}
