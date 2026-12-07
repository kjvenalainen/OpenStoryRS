use fontdue::Font;
use openstory_assets::{NodeValue, NxArchive, NxNode};
use openstory_render::GpuTexture;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

const VIEW_WIDTH: f32 = 1024.0;
const PANEL_TOP: f32 = 20.0;
const MAX_BITMAP_SIDE: u32 = 4096;
const MAX_SEARCH_INDEX_ENTRIES: usize = 10_000;
pub(super) const MAP_HELPER_PATH: &str = "MapHelper.img/worldMap";
pub(super) const MAX_VISIBLE_SEARCH_RESULTS: usize = 4;
const SEARCH_RESULT_TOP: f32 = 54.0;
const SEARCH_DEBOUNCE_DELAY: Duration = Duration::from_millis(500);
const TOWN_QUERY_IDLE_TIMEOUT: Duration = Duration::from_secs(2);
const TOWN_QUERY_LATE_REPLY_WINDOW: Duration = Duration::from_secs(10);
const ZIPANGU_WORLD_MAP: &str = "WorldMapZipangu";

// The portal-connected fields in the installed v83 Japan data. Coordinates are
// relative to the center of the 640x470 illustrated panel.
const ZIPANGU_MAPS: &[(i32, i32, i32)] = &[
    (800_000_000, -160, -105),
    (800_010_000, -126, -60),
    (800_010_001, -193, -51),
    (800_010_100, -75, -96),
    (800_020_000, -43, 2),
    (800_020_100, -26, 41),
    (800_020_101, -127, -9),
    (800_020_110, -90, 10),
    (800_020_120, -128, 47),
    (800_020_130, -170, 77),
    (800_020_200, -36, 80),
    (800_020_300, -64, 111),
    (800_020_400, -104, 133),
    (800_030_000, 0, 18),
    (801_030_000, 43, 43),
    (801_020_000, 88, 58),
    (801_010_000, 137, 39),
    (801_000_000, 190, -8),
    (801_000_001, 205, -51),
    (801_000_002, 240, -29),
    (801_000_300, 218, 56),
];

// Undirected portal connections between the displayed fields.
const ZIPANGU_ROUTES: &[(i32, i32)] = &[
    (800_000_000, 800_010_000),
    (800_000_000, 800_010_001),
    (800_010_000, 800_010_100),
    (800_010_000, 800_020_000),
    (800_010_001, 800_020_101),
    (800_020_000, 800_020_101),
    (800_020_101, 800_020_110),
    (800_020_110, 800_020_120),
    (800_020_120, 800_020_130),
    (800_020_000, 800_020_100),
    (800_020_100, 800_020_200),
    (800_020_200, 800_020_300),
    (800_020_300, 800_020_400),
    (800_020_000, 800_030_000),
    (800_030_000, 801_030_000),
    (801_030_000, 801_020_000),
    (801_020_000, 801_010_000),
    (801_010_000, 801_000_000),
    (801_000_000, 801_000_001),
    (801_000_000, 801_000_002),
    (801_000_000, 801_000_300),
];

// Waypoints follow the hand-painted roads where they are visible; coordinates
// use the same map-centered space as the destination markers.
fn zipangu_route_waypoints(from: i32, to: i32) -> &'static [(i32, i32)] {
    match (from, to) {
        (800_000_000, 800_010_000) => &[(-153, -83), (-141, -69)],
        (800_000_000, 800_010_001) => &[(-174, -81), (-185, -66)],
        (800_010_000, 800_010_100) => &[(-108, -70), (-88, -83)],
        (800_010_000, 800_020_000) => &[(-108, -42), (-86, -28), (-69, -12)],
        (800_010_001, 800_020_101) => &[(-177, -37), (-152, -20)],
        (800_020_000, 800_020_101) => &[(-70, -10), (-101, -15)],
        (800_020_101, 800_020_110) => &[(-110, -4)],
        (800_020_110, 800_020_120) => &[(-103, 25), (-115, 37)],
        (800_020_120, 800_020_130) => &[(-147, 60)],
        (800_020_000, 800_020_100) => &[(-32, 18), (-28, 29)],
        (800_020_100, 800_020_200) => &[(-25, 58), (-29, 70)],
        (800_020_200, 800_020_300) => &[(-45, 94), (-56, 102)],
        (800_020_300, 800_020_400) => &[(-79, 120), (-92, 128)],
        (800_020_000, 800_030_000) => &[(-26, 7), (-12, 13)],
        (800_030_000, 801_030_000) => &[(15, 26), (29, 36)],
        (801_030_000, 801_020_000) => &[(59, 50), (75, 57)],
        (801_020_000, 801_010_000) => &[(104, 56), (121, 49)],
        (801_010_000, 801_000_000) => &[(148, 28), (158, 15), (173, 6)],
        (801_000_000, 801_000_001) => &[(195, -29)],
        (801_000_000, 801_000_002) => &[(215, -12)],
        (801_000_000, 801_000_300) => &[(208, 17), (215, 38)],
        _ => &[],
    }
}

pub(super) struct SearchEntry {
    pub map_id: i32,
    pub title: String,
    pub world_map: String,
    title_key: String,
    description_key: String,
    map_id_key: String,
    marker_map_count: usize,
}

impl SearchEntry {
    fn match_rank(&self, query: &str) -> Option<usize> {
        if self.title_key == query {
            Some(0)
        } else if self.title_key.starts_with(query) {
            Some(1)
        } else if self.title_key.contains(query) {
            Some(2)
        } else if self.map_id_key.contains(query) {
            Some(3)
        } else if self.description_key.contains(query) {
            Some(4)
        } else {
            None
        }
    }
}

#[derive(Default)]
pub(super) struct SearchCatalog {
    entries: Vec<SearchEntry>,
}

impl SearchCatalog {
    fn region_for_map(&self, map_id: i32) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.map_id == map_id)
            .map(|entry| entry.world_map.as_str())
    }
}

#[derive(Clone)]
pub(super) struct SearchHit {
    pub bounds: HitRect,
    pub map_id: i32,
    pub world_map: String,
}

#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Debug)]
pub(super) struct LinkHit {
    pub bounds: HitRect,
    pub target: String,
    alpha: Vec<u8>,
    width: usize,
    height: usize,
}

impl LinkHit {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        if !self.bounds.contains(x, y) || self.width == 0 || self.height == 0 {
            return false;
        }

        let source_x = (((x - self.bounds.x) / self.bounds.width) * self.width as f32) as usize;
        let source_y = (((y - self.bounds.y) / self.bounds.height) * self.height as f32) as usize;
        self.alpha
            .get(source_y.saturating_mul(self.width).saturating_add(source_x))
            .is_some_and(|alpha| *alpha != 0)
    }
}

#[derive(Clone)]
pub(super) struct MarkerHit {
    pub bounds: HitRect,
    pub map_id: i32,
    pub map_ids: Vec<i32>,
    pub title: String,
    pub description: String,
    pub is_town: bool,
    path: Option<NxNode>,
}

pub(super) struct Panel {
    pub width: u32,
    pub height: u32,
    pub texture_width: u32,
    pub texture_height: u32,
    pub x: f32,
    pub y: f32,
    pub pixels: Vec<u8>,
    pub close: HitRect,
    pub zoom_out: Option<HitRect>,
    pub search_toggle: Option<HitRect>,
    pub search_close: Option<HitRect>,
    pub search_input: Option<HitRect>,
    pub search_submit: Option<HitRect>,
    pub search_hits: Vec<SearchHit>,
    pub search_result_count: usize,
    pub links: Vec<LinkHit>,
    pub markers: Vec<MarkerHit>,
    pub map_path: String,
    pub parent_map: Option<String>,
    pub zoom_out_target: Option<String>,
}

pub(super) struct State {
    pub open: bool,
    pub search_open: bool,
    pub texture: Option<GpuTexture>,
    pub map_id: Option<i32>,
    pub map_path: Option<String>,
    pub parent_map: Option<String>,
    pub zoom_out_target: Option<String>,
    pub close: Option<HitRect>,
    pub zoom_out: Option<HitRect>,
    pub search_toggle: Option<HitRect>,
    pub search_close: Option<HitRect>,
    pub search_input: Option<HitRect>,
    pub search_submit: Option<HitRect>,
    pub search_hits: Vec<SearchHit>,
    pub search_result_count: usize,
    pub search_catalog: Option<SearchCatalog>,
    pub search_query: String,
    pub search_caret: usize,
    pub search_applied_query: String,
    pub search_due_at: Option<Instant>,
    pub search_scroll: usize,
    pub search_focused: bool,
    pub selected_route_map_id: Option<i32>,
    pub links: Vec<LinkHit>,
    pub markers: Vec<MarkerHit>,
    pub hovered_link: Option<usize>,
    pub hovered_marker: Option<usize>,
    pub visited_towns: HashSet<i32>,
    pub town_cache_character: Option<i32>,
    pub town_cache_ready: bool,
    pub town_query_pending: bool,
    pub town_query_sent_at: Option<Instant>,
    pub town_query_received_reply: bool,
    pub town_query_timed_out: bool,
    pub pending_town_travel: Option<(i32, Instant)>,
    pub last_marker_click: Option<(usize, Instant)>,
    pub x: f32,
    pub y: f32,
    pub width: u32,
    pub height: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            search_open: true,
            texture: None,
            map_id: None,
            map_path: None,
            parent_map: None,
            zoom_out_target: None,
            close: None,
            zoom_out: None,
            search_toggle: None,
            search_close: None,
            search_input: None,
            search_submit: None,
            search_hits: Vec::new(),
            search_result_count: 0,
            search_catalog: None,
            search_query: String::new(),
            search_caret: 0,
            search_applied_query: String::new(),
            search_due_at: None,
            search_scroll: 0,
            search_focused: false,
            selected_route_map_id: None,
            links: Vec::new(),
            markers: Vec::new(),
            hovered_link: None,
            hovered_marker: None,
            visited_towns: HashSet::new(),
            town_cache_character: None,
            town_cache_ready: false,
            town_query_pending: false,
            town_query_sent_at: None,
            town_query_received_reply: false,
            town_query_timed_out: false,
            pending_town_travel: None,
            last_marker_click: None,
            x: 0.0,
            y: 0.0,
            width: 0,
            height: 0,
        }
    }
}

impl State {
    pub fn select_route(&mut self, map_id: i32) {
        self.selected_route_map_id = Some(map_id);
    }

    pub fn toggle_route(&mut self, marker: &MarkerHit) {
        if self
            .selected_route_map_id
            .is_some_and(|selected| marker.map_ids.contains(&selected))
        {
            self.selected_route_map_id = None;
        } else {
            self.select_route(marker.map_id);
        }
    }

    pub fn escape(&mut self) -> bool {
        if self.search_open && (self.search_focused || !self.search_query.is_empty()) {
            self.search_query.clear();
            self.schedule_search();
            self.search_focused = false;
            self.hovered_link = None;
            self.hovered_marker = None;
            self.last_marker_click = None;
            true
        } else {
            self.open = false;
            false
        }
    }

    pub fn expire_town_query(&mut self, now: Instant) {
        let Some(sent_at) = self.town_query_sent_at else {
            return;
        };
        let idle = now.saturating_duration_since(sent_at);
        if self.town_query_pending && idle >= TOWN_QUERY_IDLE_TIMEOUT {
            self.town_query_pending = false;
            self.town_query_timed_out = !self.town_query_received_reply;
        }
        if idle > TOWN_QUERY_LATE_REPLY_WINDOW {
            self.town_query_sent_at = None;
            self.town_query_timed_out = false;
        }
    }

    pub fn consume_visited_town_reply(&mut self, message: &str, now: Instant) -> bool {
        self.expire_town_query(now);
        if self.town_query_sent_at.is_none() {
            return false;
        }
        let has_more = match parse_visited_town_reply(message) {
            Some(VisitedTownReply::Header) => true,
            Some(VisitedTownReply::Empty) => {
                self.visited_towns.clear();
                false
            }
            Some(VisitedTownReply::Town(id)) if self.town_query_received_reply => {
                self.visited_towns.insert(id);
                true
            }
            _ => return false,
        };
        self.town_query_pending = has_more;
        self.town_query_sent_at = has_more.then_some(now);
        self.town_query_received_reply = true;
        self.town_cache_ready = true;
        self.town_query_timed_out = false;
        true
    }

    pub fn schedule_search(&mut self) {
        self.search_scroll = 0;
        self.search_applied_query.clear();
        self.search_due_at = if self.search_query.trim().is_empty() {
            None
        } else {
            Some(Instant::now() + SEARCH_DEBOUNCE_DELAY)
        };
    }
}

impl State {
    pub fn set_layout(&mut self, panel: Panel) {
        self.x = panel.x;
        self.y = panel.y;
        self.width = panel.width;
        self.height = panel.height;
        self.close = Some(panel.close);
        self.zoom_out = panel.zoom_out;
        self.search_toggle = panel.search_toggle;
        self.search_close = panel.search_close;
        self.search_input = panel.search_input;
        self.search_submit = panel.search_submit;
        self.search_hits = panel.search_hits;
        self.search_result_count = panel.search_result_count;
        self.links = panel.links;
        self.markers = panel.markers;
        if self
            .hovered_link
            .is_some_and(|index| index >= self.links.len())
        {
            self.hovered_link = None;
        }
        if self
            .hovered_marker
            .is_some_and(|index| index >= self.markers.len())
        {
            self.hovered_marker = None;
        }
        self.map_path = Some(panel.map_path);
        self.parent_map = panel.parent_map;
        self.zoom_out_target = panel.zoom_out_target;
    }
}

pub(super) fn load_search_catalog(
    map_archive: &NxArchive,
    strings: &NxArchive,
) -> Result<SearchCatalog, String> {
    let map_folder = resolve(&map_archive.root(), "WorldMap")?;
    let mut entries = HashMap::new();
    for region in children(&map_folder)? {
        let Some(region_file) = region.name().ok() else {
            continue;
        };
        if !region_file.starts_with("WorldMap") || region_file == "WorldMap.img" {
            continue;
        }
        let Some(world_map) = region_file.strip_suffix(".img") else {
            continue;
        };
        let Some(map_list) = optional_child(&region, "MapList")? else {
            continue;
        };
        for marker in children(&map_list)? {
            let map_ids = integer_children(&marker, "mapNo");
            if map_ids.is_empty() {
                continue;
            }
            let marker_map_count = map_ids.len();
            let direct_title = string_child(&marker, "title");
            let direct_description = string_child(&marker, "desc");
            for map_id in map_ids {
                if entries.len() >= MAX_SEARCH_INDEX_ENTRIES && !entries.contains_key(&map_id) {
                    continue;
                }
                let category = super::map_string_category(map_id);
                let title = super::map_string_name(strings, map_id)
                    .or_else(|| direct_title.clone())
                    .unwrap_or_else(|| "Unknown map".to_owned());
                let description = direct_description
                    .clone()
                    .or_else(|| {
                        super::nx_string_value(
                            strings,
                            &format!("Map.img/{category}/{map_id}/mapDesc"),
                        )
                    })
                    .unwrap_or_default();
                let title_key = title.to_lowercase();
                let description_key = format!(
                    "{} {} {}",
                    description,
                    direct_title.as_deref().unwrap_or_default(),
                    super::map_string_street_name(strings, map_id).unwrap_or_default(),
                )
                .to_lowercase();
                entries
                    .entry(map_id)
                    .and_modify(|entry: &mut SearchEntry| {
                        entry.description_key.push(' ');
                        entry.description_key.push_str(&description_key);
                        if marker_map_count < entry.marker_map_count {
                            entry.world_map = world_map.to_owned();
                            entry.marker_map_count = marker_map_count;
                        }
                    })
                    .or_insert_with(|| SearchEntry {
                        map_id,
                        title,
                        world_map: world_map.to_owned(),
                        title_key,
                        description_key,
                        map_id_key: map_id.to_string(),
                        marker_map_count,
                    });
            }
        }
    }
    for &(map_id, _, _) in ZIPANGU_MAPS {
        let path = format!("Map/Map8/{map_id:09}.img");
        if optional_resolve(&map_archive.root(), &path)?.is_none() {
            continue;
        }
        let title = super::map_string_name(strings, map_id).unwrap_or_else(|| "Unknown map".into());
        let category = super::map_string_category(map_id);
        let description =
            super::nx_string_value(strings, &format!("Map.img/{category}/{map_id}/mapDesc"))
                .unwrap_or_default();
        entries.insert(
            map_id,
            SearchEntry {
                map_id,
                title_key: title.to_lowercase(),
                description_key: format!(
                    "{} {} zipangu",
                    description,
                    super::map_string_street_name(strings, map_id).unwrap_or_default()
                )
                .to_lowercase(),
                title,
                world_map: ZIPANGU_WORLD_MAP.into(),
                map_id_key: map_id.to_string(),
                marker_map_count: 1,
            },
        );
    }
    let mut entries = entries.into_values().collect::<Vec<_>>();
    entries.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then_with(|| left.map_id.cmp(&right.map_id))
    });
    Ok(SearchCatalog { entries })
}

enum VisitedTownReply {
    Header,
    Empty,
    Town(i32),
}

fn parse_visited_town_reply(message: &str) -> Option<VisitedTownReply> {
    let message = message.trim();
    if message == "You have not visited any towns yet." {
        return Some(VisitedTownReply::Empty);
    }
    if message == "Visited towns:"
        || message
            .strip_prefix("Visited towns (")
            .is_some_and(|rest| rest.ends_with("):"))
    {
        return Some(VisitedTownReply::Header);
    }
    let (name, id) = message.strip_suffix(')')?.rsplit_once(" (map ID ")?;
    if name.trim().is_empty() || id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let id = id.parse::<i32>().ok()?;
    (id <= 999_999_999).then_some(VisitedTownReply::Town(id))
}

#[derive(Clone)]
struct Sprite {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    origin_x: f32,
    origin_y: f32,
}

pub(super) fn render(
    map_archive: &NxArchive,
    ui_archive: &NxArchive,
    map_id: i32,
    requested_map: Option<&str>,
    search_open: bool,
    search_query: &str,
    search_caret: usize,
    search_applied_query: &str,
    search_pending: bool,
    search_focused: bool,
    search_catalog: Option<&SearchCatalog>,
    search_scroll: usize,
    hovered_link: Option<usize>,
    hovered_marker: Option<usize>,
    selected_route_map_id: Option<i32>,
    visited_towns: &HashSet<i32>,
    strings: &NxArchive,
    font: &Font,
) -> Result<Panel, String> {
    let ui_root = ui_archive.root();
    let map_root = map_archive.root();
    // The installed archive is v83: these authored window pieces live in
    // UIWindow.img, while the newer UIWindow2 path is only an alias.
    let world_map_ui = resolve(&ui_root, "UIWindow.img/WorldMap")?;
    let search_background = optional_resolve(&world_map_ui, "WorldMapSearch/backgrnd")?
        .and_then(|node| sprite(&node).ok());
    let search_notice = optional_resolve(&world_map_ui, "WorldMapSearch/notice")?
        .and_then(|node| sprite(&node).ok());
    let search_panel_in_side = search_open && search_background.is_some();
    let map_folder = resolve(&map_root, "WorldMap")?;
    let selected_path = requested_map
        .map(str::to_owned)
        .or_else(|| {
            search_catalog
                .and_then(|catalog| catalog.region_for_map(map_id))
                .map(str::to_owned)
        })
        .unwrap_or_else(|| format!("WorldMap0{}", map_id / 10_000_000));
    let zipangu = selected_path == ZIPANGU_WORLD_MAP;
    let (map_path, map_data) = if zipangu {
        (
            ZIPANGU_WORLD_MAP.to_owned(),
            resolve(&map_folder, "WorldMap.img")?,
        )
    } else {
        resolve_world_map(&map_folder, &selected_path)?
    };
    let parent_map = if zipangu {
        Some("WorldMap".into())
    } else {
        string_child(&map_data, "info/parentMap")
    };
    let zoom_out_target = if zipangu {
        Some("WorldMap".into())
    } else {
        world_map_root_path(&map_folder, &map_path, &map_data)
    };
    let base_sprite = if zipangu {
        zipangu_background()?
    } else {
        let base_node = optional_resolve(&map_data, "BaseImg/0")?
            .or(optional_resolve(&map_data, "BaseImg")?)
            .ok_or_else(|| format!("world map {map_path:?} has no BaseImg"))?;
        sprite(&base_node)?
    };
    let border_width = base_sprite.width.saturating_add(14);
    let border_height = base_sprite.height.saturating_add(66);
    let search_width = if search_panel_in_side {
        search_background.as_ref().map_or(220, |image| image.width)
    } else {
        0
    };
    let width = border_width.saturating_add(search_width).min(1024);
    let height = border_height
        .max(if search_panel_in_side {
            search_background.as_ref().map_or(0, |image| image.height)
        } else {
            0
        })
        .min(768);
    if width == 0
        || height == 0
        || width > MAX_BITMAP_SIDE as usize
        || height > MAX_BITMAP_SIDE as usize
    {
        return Err(format!(
            "world map panel has invalid dimensions {width}x{height}"
        ));
    }
    let map_helper = resolve(&map_root, MAP_HELPER_PATH)?;

    let x = ((VIEW_WIDTH - width as f32) / 2.0).max(0.0);
    let y = PANEL_TOP;
    let mut pixels = vec![0; width * height * 4];
    let close_bounds = super::ui_dialog::inventory_close(border_width as f32);
    super::ui_dialog::NxDialog::new(&mut pixels, width, height, ui_archive).inventory_window(
        super::ui_foundation::UiRect::new(0.0, 0.0, border_width as f32, border_height as f32),
        font,
        "World Map",
        close_bounds,
    )?;
    if search_open {
        if let Some(image) = search_background.as_ref() {
            blit(
                &mut pixels,
                width,
                height,
                image,
                border_width as f32,
                0.0,
                1.0,
            );
        }
        if let Some(image) = search_notice.as_ref() {
            blit(
                &mut pixels,
                width,
                height,
                image,
                border_width as f32,
                0.0,
                1.0,
            );
        }
    }

    let content_anchor_x = 7.0 + base_sprite.width as f32 / 2.0;
    let content_anchor_y = 33.0 + base_sprite.height as f32 / 2.0;
    let available_width = base_sprite.width.max(1) as f32;
    let available_height = base_sprite.height.max(1) as f32;
    let map_scale = (available_width / base_sprite.width as f32)
        .min(available_height / base_sprite.height as f32)
        .min(1.0)
        .max(0.1);
    blit(
        &mut pixels,
        width,
        height,
        &base_sprite,
        content_anchor_x,
        content_anchor_y,
        map_scale,
    );
    // Retain the unadorned background so the high-resolution artwork can be
    // restored behind logical-resolution controls, routes, and marker overlays.
    let zipangu_base = zipangu.then(|| pixels.clone());
    if zipangu {
        draw_zipangu_border(&mut pixels, width, height);
        draw_zipangu_routes(
            &mut pixels,
            width,
            height,
            content_anchor_x,
            content_anchor_y,
            map_scale,
            search_catalog,
            search_applied_query,
        );
    }

    let mut links = Vec::new();
    if !zipangu && let Some(map_links) = optional_resolve(&map_data, "MapLink")? {
        for entry in children(&map_links)? {
            let Some(link) = optional_child(&entry, "link")? else {
                continue;
            };
            let (Some(link_map), Some(link_image_node)) = (
                string_child(&link, "linkMap"),
                optional_child(&link, "linkImg")?,
            ) else {
                continue;
            };
            let Ok(image) = sprite(&link_image_node) else {
                continue;
            };
            let left = x + content_anchor_x + (0.0 - image.origin_x) * map_scale;
            let top = y + content_anchor_y + (0.0 - image.origin_y) * map_scale;
            if hovered_link == Some(links.len() + usize::from(map_path == "WorldMap")) {
                blit(
                    &mut pixels,
                    width,
                    height,
                    &image,
                    content_anchor_x,
                    content_anchor_y,
                    map_scale,
                );
            }
            links.push(LinkHit {
                bounds: HitRect {
                    x: left,
                    y: top,
                    width: image.width as f32 * map_scale,
                    height: image.height as f32 * map_scale,
                },
                target: link_map,
                alpha: image.pixels.chunks_exact(4).map(|pixel| pixel[3]).collect(),
                width: image.width,
                height: image.height,
            });
        }
    }

    if map_path == "WorldMap" {
        let (left, top) = (32.0, 84.0);
        let image = zipangu_overview_sprite()?;
        blit(&mut pixels, width, height, &image, left, top, 1.0);
        if hovered_link == Some(0) {
            highlight_zipangu_island(
                &mut pixels,
                width,
                height,
                &image,
                left as usize,
                top as usize,
            );
        }
        links.insert(
            0,
            LinkHit {
                bounds: HitRect {
                    x: x + left,
                    y: y + top,
                    width: image.width as f32,
                    height: image.height as f32,
                },
                target: ZIPANGU_WORLD_MAP.into(),
                alpha: image.pixels.chunks_exact(4).map(|pixel| pixel[3]).collect(),
                width: image.width,
                height: image.height,
            },
        );
    }

    let normalized_query = search_applied_query.trim().to_lowercase();
    let mut search_result_buckets = [0; 5];
    if !normalized_query.is_empty()
        && let Some(catalog) = search_catalog
    {
        for entry in &catalog.entries {
            if let Some(rank) = entry.match_rank(&normalized_query) {
                search_result_buckets[rank] += 1;
            }
        }
    }
    let search_result_count: usize = search_result_buckets.iter().sum();
    let first_result =
        search_scroll.min(search_result_count.saturating_sub(MAX_VISIBLE_SEARCH_RESULTS));
    let mut search_hits = Vec::new();
    let mut markers = Vec::new();
    let mut marker_visuals = Vec::new();
    if !zipangu && let Some(map_list) = optional_resolve(&map_data, "MapList")? {
        let map_image = optional_child(&map_helper, "mapImage")?;
        for entry in children(&map_list)? {
            let Some((spot_x, spot_y)) = vector_child(&entry, "spot") else {
                continue;
            };
            let map_ids = integer_children(&entry, "mapNo");
            let title = string_child(&entry, "title");
            let description = string_child(&entry, "desc")
                .or_else(|| {
                    map_ids.first().and_then(|id| {
                        let category = super::map_string_category(*id);
                        super::nx_string_value(strings, &format!("Map.img/{category}/{id}/mapDesc"))
                    })
                })
                .unwrap_or_default();
            if !normalized_query.is_empty() {
                let map_id_matches = map_ids
                    .iter()
                    .any(|id| id.to_string().contains(&normalized_query));
                let title_matches = title
                    .as_deref()
                    .is_some_and(|name| name.to_lowercase().contains(&normalized_query));
                let localized_name_matches = map_ids.iter().any(|id| {
                    super::map_string_name(strings, *id)
                        .is_some_and(|name| name.to_lowercase().contains(&normalized_query))
                });
                let description_matches = description.to_lowercase().contains(&normalized_query);
                if !map_id_matches
                    && !title_matches
                    && !localized_name_matches
                    && !description_matches
                {
                    continue;
                }
            }
            let spot_type = integer_child(&entry, "type").unwrap_or(0).clamp(0, 3) as usize;
            let marker = map_image
                .as_ref()
                .and_then(|node| optional_child(node, &spot_type.to_string()).ok().flatten())
                .and_then(|node| sprite(&node).ok());
            let (marker_origin_x, marker_origin_y, marker_width, marker_height) =
                marker.as_ref().map_or((6.0, 6.0, 12.0, 12.0), |image| {
                    (
                        image.origin_x,
                        image.origin_y,
                        image.width as f32,
                        image.height as f32,
                    )
                });
            let map_title = title
                .clone()
                .or_else(|| {
                    map_ids
                        .first()
                        .and_then(|id| super::map_string_name(strings, *id))
                })
                .unwrap_or_else(|| "Unknown map".to_owned());
            let is_town = map_ids
                .iter()
                .any(|town_id| is_town_map(map_archive, *town_id));
            let path_node = optional_child(&entry, "path")?;
            markers.push(MarkerHit {
                bounds: HitRect {
                    x: x + content_anchor_x + (spot_x as f32 - marker_origin_x) * map_scale,
                    y: y + content_anchor_y + (spot_y as f32 - marker_origin_y) * map_scale,
                    width: marker_width * map_scale,
                    height: marker_height * map_scale,
                },
                map_id: map_ids.first().copied().unwrap_or_default(),
                map_ids: map_ids.clone(),
                title: map_title,
                description,
                is_town,
                path: path_node,
            });
            marker_visuals.push((
                marker,
                spot_x,
                spot_y,
                spot_type,
                map_ids.contains(&map_id),
                selected_route_map_id.is_some_and(|target| map_ids.contains(&target)),
                map_ids
                    .iter()
                    .any(|town_id| visited_towns.contains(town_id)),
                is_town,
            ));
        }
    }

    if zipangu {
        let map_image = optional_child(&map_helper, "mapImage")?;
        for &(id, spot_x, spot_y) in ZIPANGU_MAPS {
            let Some(entry) = search_catalog
                .and_then(|catalog| catalog.entries.iter().find(|entry| entry.map_id == id))
            else {
                continue;
            };
            if !normalized_query.is_empty() && entry.match_rank(&normalized_query).is_none() {
                continue;
            }
            let is_town = is_town_map(map_archive, id);
            let spot_type = if is_town { 0 } else { 1 };
            let marker = map_image
                .as_ref()
                .and_then(|node| optional_child(node, &spot_type.to_string()).ok().flatten())
                .and_then(|node| sprite(&node).ok());
            let (ox, oy, mw, mh) = marker.as_ref().map_or((6.0, 6.0, 12.0, 12.0), |image| {
                (
                    image.origin_x,
                    image.origin_y,
                    image.width as f32,
                    image.height as f32,
                )
            });
            markers.push(MarkerHit {
                bounds: HitRect {
                    x: x + content_anchor_x + (spot_x as f32 - ox) * map_scale,
                    y: y + content_anchor_y + (spot_y as f32 - oy) * map_scale,
                    width: mw * map_scale,
                    height: mh * map_scale,
                },
                map_id: id,
                map_ids: vec![id],
                title: entry.title.clone(),
                description: super::map_string_street_name(strings, id).unwrap_or_default(),
                is_town,
                path: None,
            });
            marker_visuals.push((
                marker,
                spot_x,
                spot_y,
                spot_type,
                id == map_id,
                selected_route_map_id == Some(id),
                visited_towns.contains(&id),
                is_town,
            ));
        }
    }

    let selected_marker = selected_route_map_id.and_then(|map_id| {
        markers
            .iter()
            .find(|marker| marker.map_ids.contains(&map_id))
    });
    if let Some(path) = hovered_marker
        .and_then(|index| markers.get(index))
        .and_then(|marker| marker.path.as_ref())
        .or_else(|| selected_marker.and_then(|marker| marker.path.as_ref()))
        .and_then(|node| sprite(node).ok())
    {
        blit(
            &mut pixels,
            width,
            height,
            &path,
            content_anchor_x,
            content_anchor_y,
            map_scale,
        );
    }
    for (
        marker,
        spot_x,
        spot_y,
        spot_type,
        is_current_map,
        is_route_target,
        is_visited_town,
        is_town,
    ) in marker_visuals
    {
        let anchor_x = content_anchor_x + spot_x as f32 * map_scale;
        let anchor_y = content_anchor_y + spot_y as f32 * map_scale;
        if let Some(marker) = marker {
            blit_tinted(
                &mut pixels,
                width,
                height,
                &marker,
                anchor_x,
                anchor_y,
                map_scale,
                if !is_town {
                    [255, 255, 255]
                } else if is_visited_town {
                    [62, 142, 230]
                } else {
                    [170, 170, 170]
                },
            );
        }
        if is_town {
            draw_town_status_marker(
                &mut pixels,
                width,
                height,
                anchor_x,
                anchor_y,
                is_visited_town,
            );
        }
        if is_current_map || is_route_target {
            if let Ok(Some(npc_marker)) =
                optional_resolve(&map_helper, &format!("npcPos{spot_type}"))
            {
                if is_current_map
                    && let Some(frame) =
                        first_frame(&npc_marker).and_then(|node| sprite(&node).ok())
                {
                    blit(
                        &mut pixels,
                        width,
                        height,
                        &frame,
                        anchor_x,
                        anchor_y,
                        map_scale,
                    );
                }
            }
            if let Some(pin) = position_pin_frame(&map_helper).and_then(|node| sprite(&node).ok()) {
                blit(
                    &mut pixels,
                    width,
                    height,
                    &pin,
                    anchor_x,
                    anchor_y,
                    map_scale,
                );
            }
        }
    }

    if let Some(marker) = hovered_marker.and_then(|index| markers.get(index)) {
        let tooltip_in_search_panel = search_panel_in_side && normalized_query.is_empty();
        let tooltip_width = if tooltip_in_search_panel {
            search_width.saturating_sub(18)
        } else {
            220
        };
        let tooltip_x = if tooltip_in_search_panel {
            border_width as f32 + 9.0
        } else {
            (marker.bounds.x - x + 10.0)
                .clamp(8.0, border_width.saturating_sub(tooltip_width + 8) as f32)
        };
        let title = super::wrap_dialogue_text(
            font,
            &marker.title,
            14.0,
            tooltip_width.saturating_sub(10),
            &super::EMPTY_NPC_INLINE_ICONS,
        );
        let description = super::wrap_dialogue_text(
            font,
            &marker.description,
            14.0,
            tooltip_width.saturating_sub(10),
            &super::EMPTY_NPC_INLINE_ICONS,
        );
        let is_route_target =
            selected_route_map_id.is_some_and(|map_id| marker.map_ids.contains(&map_id));
        let title_height = title.lines().count().max(1) as f32 * 16.0;
        let detail_height =
            description.lines().count() as f32 * 16.0 + if is_route_target { 16.0 } else { 0.0 };
        let tooltip_height = title_height + detail_height + 6.0;
        let tooltip_y = if tooltip_in_search_panel {
            54.0
        } else {
            (marker.bounds.y - y + 12.0)
                .clamp(36.0, (border_height as f32 - tooltip_height).max(36.0))
        };
        draw_shadowed_text_color(
            &mut pixels,
            width,
            height,
            font,
            &title,
            tooltip_x + 5.0,
            tooltip_y + 3.0,
            [255, 255, 255],
        );
        let mut detail_y = tooltip_y + 3.0 + title_height;
        if is_route_target {
            draw_shadowed_text_color(
                &mut pixels,
                width,
                height,
                font,
                "Route selected",
                tooltip_x + 5.0,
                detail_y,
                [255, 255, 255],
            );
            detail_y += 16.0;
        }
        if !description.is_empty() {
            draw_shadowed_text_color(
                &mut pixels,
                width,
                height,
                font,
                &description,
                tooltip_x + 5.0,
                detail_y,
                [255, 255, 255],
            );
        }
    }

    let close_sprite = sprite(&resolve(&ui_root, super::ui_dialog::CLOSE_BUTTON_ART)?)?;
    let close = HitRect {
        x: x + close_bounds.x,
        y: y + close_bounds.y,
        width: close_bounds.width,
        height: close_bounds.height,
    };

    let zoom_out = if zoom_out_target
        .as_ref()
        .is_some_and(|parent| !parent.is_empty() && parent != &map_path)
    {
        Some(draw_world_view_button(
            &mut pixels,
            width,
            height,
            ui_archive,
            font,
            border_width,
            border_height,
            x,
            y,
        )?)
    } else {
        None
    };

    let search_toggle = draw_button(
        &mut pixels,
        width,
        height,
        &world_map_ui,
        "BtSearch",
        0.0,
        0.0,
        x,
        y,
    )?;
    let mut search_submit = None;
    if search_open {
        let _ = draw_button(
            &mut pixels,
            width,
            height,
            &world_map_ui,
            "BtAutoFly_1",
            0.0,
            0.0,
            x,
            y,
        )?;
        let _ = draw_button(
            &mut pixels,
            width,
            height,
            &world_map_ui,
            "BtNaviRegister",
            0.0,
            0.0,
            x,
            y,
        )?;
        search_submit = draw_button(
            &mut pixels,
            width,
            height,
            &world_map_ui,
            "WorldMapSearch/BtAllsearch",
            border_width as f32,
            0.0,
            x,
            y,
        )?;
    }
    let search_content_x = if search_panel_in_side {
        border_width as f32
    } else {
        border_width.saturating_sub(350) as f32
    };
    let search_input_top = if search_panel_in_side { 18.0 } else { 40.0 };
    let input_left = search_content_x + 14.0;
    let input_width = if search_panel_in_side {
        let available = search_width.saturating_sub(28) as f32;
        search_submit.map_or(available, |button| {
            available.min((button.x - x - input_left - 4.0).max(81.0))
        })
    } else {
        320.0_f32.min((border_width as f32 - input_left - 14.0).max(0.0))
    };
    let search_input = search_open.then(|| HitRect {
        x: x + input_left,
        y: y + search_input_top,
        width: input_width,
        height: 20.0,
    });
    if search_input.is_some() {
        fill_rect(
            &mut pixels,
            width,
            height,
            input_left as usize,
            search_input_top as usize,
            input_width as usize,
            20,
            [90, 80, 71, 255],
        );
        fill_rect(
            &mut pixels,
            width,
            height,
            input_left as usize + 1,
            search_input_top as usize + 1,
            (input_width as usize).saturating_sub(2),
            18,
            [244, 246, 247, 255],
        );
        let caret = super::text_input::clamp_cursor(search_query, search_caret);
        let start =
            super::text_input::visible_start(font, search_query, caret, 14.0, input_width - 6.0);
        let visible_query = if search_query.is_empty() {
            "Search maps".to_owned()
        } else if search_focused {
            search_query[start
                ..super::text_input::visible_end(
                    font,
                    search_query,
                    start,
                    14.0,
                    input_width - 6.0,
                )]
                .to_owned()
        } else {
            fit_text(font, search_query, input_width - 6.0)
        };
        draw_text_color(
            &mut pixels,
            width,
            height,
            font,
            &visible_query,
            search_content_x + 16.0,
            search_input_top + 2.0,
            if search_query.is_empty() {
                [118, 105, 88]
            } else {
                [30, 24, 18]
            },
        );
        if search_focused {
            let caret_x = search_content_x
                + 16.0
                + if search_query.is_empty() {
                    0.0
                } else {
                    text_width(font, &search_query[start..caret]).min(input_width - 5.0)
                };
            fill_rect(
                &mut pixels,
                width,
                height,
                caret_x.max(0.0) as usize,
                search_input_top as usize + 4,
                1,
                13,
                [35, 26, 18, 255],
            );
        }
    }
    if search_open && search_pending && !search_query.trim().is_empty() {
        let list_x = if search_panel_in_side {
            border_width as usize + 8
        } else {
            search_content_x as usize + 14
        };
        if !search_panel_in_side {
            fill_rect(
                &mut pixels,
                width,
                height,
                list_x,
                search_input_top as usize + 24,
                input_width as usize,
                106,
                [90, 80, 71, 255],
            );
            fill_rect(
                &mut pixels,
                width,
                height,
                list_x + 1,
                search_input_top as usize + 25,
                (input_width as usize).saturating_sub(2),
                104,
                [241, 242, 239, 255],
            );
        }
        draw_text_color(
            &mut pixels,
            width,
            height,
            font,
            "Searching…",
            list_x as f32 + 4.0,
            if search_panel_in_side {
                40.0
            } else {
                search_input_top + 27.0
            },
            if search_panel_in_side {
                [255, 255, 255]
            } else {
                [65, 55, 45]
            },
        );
    }
    if search_open && !normalized_query.is_empty() {
        let list_x = if search_panel_in_side {
            border_width as usize + 8
        } else {
            search_content_x as usize + 14
        };
        let list_width = if search_panel_in_side {
            search_width.saturating_sub(16)
        } else {
            input_width as usize
        };
        let mut visible_results = Vec::new();
        let mut remaining_skip = first_result;
        if let Some(catalog) = search_catalog {
            for (rank, &bucket_count) in search_result_buckets.iter().enumerate() {
                if remaining_skip >= bucket_count {
                    remaining_skip -= bucket_count;
                    continue;
                }
                let bucket_skip = remaining_skip;
                remaining_skip = 0;
                for result in catalog
                    .entries
                    .iter()
                    .filter(|entry| entry.match_rank(&normalized_query) == Some(rank))
                    .skip(bucket_skip)
                    .take(MAX_VISIBLE_SEARCH_RESULTS - visible_results.len())
                {
                    let wrapped = super::wrap_dialogue_text(
                        font,
                        &result.title,
                        14.0,
                        list_width.saturating_sub(8),
                        &super::EMPTY_NPC_INLINE_ICONS,
                    );
                    let row_height = (wrapped.lines().count().max(1) * 16 + 4).max(20);
                    visible_results.push((result, wrapped, row_height));
                }
                if visible_results.len() == MAX_VISIBLE_SEARCH_RESULTS {
                    break;
                }
            }
        }
        let list_height = 23
            + visible_results
                .iter()
                .map(|(_, _, height)| height)
                .sum::<usize>();
        let results_label = if search_result_count == 0 {
            "No maps found".to_owned()
        } else {
            format!("{} matches", search_result_count)
        };
        let list_top = search_input_top as usize + 24;
        if !search_panel_in_side {
            fill_rect(
                &mut pixels,
                width,
                height,
                list_x,
                list_top,
                list_width,
                list_height.max(24),
                [90, 80, 71, 255],
            );
            fill_rect(
                &mut pixels,
                width,
                height,
                list_x + 1,
                list_top + 1,
                list_width - 2,
                list_height.saturating_sub(2).max(22),
                [241, 242, 239, 255],
            );
        }
        draw_text_color(
            &mut pixels,
            width,
            height,
            font,
            &results_label,
            list_x as f32 + 4.0,
            if search_panel_in_side {
                40.0
            } else {
                list_top as f32 + 3.0
            },
            if search_panel_in_side {
                [255, 255, 255]
            } else {
                [65, 55, 45]
            },
        );
        let search_results_top = if search_panel_in_side {
            SEARCH_RESULT_TOP
        } else {
            list_top as f32 + 23.0
        };
        let mut row_y = search_results_top;
        for (result, wrapped, row_height) in visible_results {
            draw_text_color(
                &mut pixels,
                width,
                height,
                font,
                &wrapped,
                list_x as f32 + 4.0,
                row_y + 1.0,
                if search_panel_in_side {
                    [255, 255, 255]
                } else {
                    [40, 35, 30]
                },
            );
            search_hits.push(SearchHit {
                bounds: HitRect {
                    x: x + list_x as f32,
                    y: y + row_y,
                    width: list_width as f32,
                    height: row_height as f32,
                },
                map_id: result.map_id,
                world_map: result.world_map.clone(),
            });
            row_y += row_height as f32;
        }
    }
    let search_close = if search_panel_in_side {
        Some({
            let anchor_x = search_width as f32 + close_bounds.x;
            let anchor_y = close_bounds.y;
            blit(
                &mut pixels,
                width,
                height,
                &close_sprite,
                anchor_x,
                anchor_y,
                1.0,
            );
            HitRect {
                x: x + anchor_x,
                y: y + anchor_y,
                width: close_bounds.width,
                height: close_bounds.height,
            }
        })
    } else {
        None
    };
    let search_toggle = if search_background.is_some() {
        search_toggle
    } else {
        None
    };

    let (pixels, texture_width, texture_height) = if let Some(base) = zipangu_base {
        let artwork = zipangu_background_high_resolution()?;
        (
            compose_high_resolution_zipangu(&pixels, &base, width, height, &artwork),
            width * 2,
            height * 2,
        )
    } else {
        (pixels, width, height)
    };
    Ok(Panel {
        width: width as u32,
        height: height as u32,
        texture_width: texture_width as u32,
        texture_height: texture_height as u32,
        x,
        y,
        pixels,
        close,
        zoom_out,
        search_toggle,
        search_close,
        search_input,
        search_submit,
        search_hits,
        search_result_count,
        links,
        markers,
        map_path,
        parent_map,
        zoom_out_target,
    })
}

fn draw_button(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    button_root: &NxNode,
    path: &str,
    anchor_x: f32,
    anchor_y: f32,
    screen_x: f32,
    screen_y: f32,
) -> Result<Option<HitRect>, String> {
    let Some(button) = optional_resolve(button_root, path)? else {
        return Ok(None);
    };
    let Some(normal) =
        optional_resolve(&button, "normal/0")?.or(optional_resolve(&button, "normal")?)
    else {
        return Ok(None);
    };
    let image = sprite(&normal)?;
    blit(pixels, width, height, &image, anchor_x, anchor_y, 1.0);
    Ok(Some(HitRect {
        x: screen_x + anchor_x - image.origin_x,
        y: screen_y + anchor_y - image.origin_y,
        width: image.width as f32,
        height: image.height as f32,
    }))
}

fn draw_world_view_button(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    ui_archive: &NxArchive,
    font: &Font,
    panel_width: usize,
    panel_height: usize,
    screen_x: f32,
    screen_y: f32,
) -> Result<HitRect, String> {
    let bounds = super::ui_dialog::right_aligned_footer(
        panel_width as f32 - 8.0,
        panel_height as f32,
        [78.0],
    )[0];
    let mut dialog = super::ui_dialog::NxDialog::new(pixels, width, height, ui_archive);
    dialog.labeled_button(
        bounds,
        super::ui_dialog::NxButton::new("Basic.img/BtYes2", super::ui_dialog::ButtonState::Normal),
        font,
        "World View",
    )?;
    drop(dialog);
    Ok(HitRect {
        x: screen_x + bounds.x,
        y: screen_y + bounds.y,
        width: bounds.width,
        height: bounds.height,
    })
}

fn resolve_world_map(folder: &NxNode, desired: &str) -> Result<(String, NxNode), String> {
    let path = format!("{desired}.img");
    if let Some(map) = optional_child(folder, &path)? {
        return Ok((desired.to_owned(), map));
    }
    let fallback = optional_child(folder, "WorldMap.img")?
        .ok_or_else(|| format!("WorldMap/{path} and WorldMap/WorldMap.img are missing"))?;
    Ok(("WorldMap".to_owned(), fallback))
}

fn world_map_root_path(folder: &NxNode, start_path: &str, start_map: &NxNode) -> Option<String> {
    let mut current_path = start_path.to_owned();
    let mut current_map = start_map.clone();
    let mut seen = HashSet::from([current_path.clone()]);
    for _ in 0..16 {
        let Some(parent) =
            string_child(&current_map, "info/parentMap").filter(|parent| !parent.is_empty())
        else {
            break;
        };
        let (parent_path, parent_map) = resolve_world_map(folder, &parent).ok()?;
        if !seen.insert(parent_path.clone()) {
            break;
        }
        current_path = parent_path;
        current_map = parent_map;
    }
    (current_path != start_path).then_some(current_path)
}

fn resolve(node: &NxNode, path: &str) -> Result<NxNode, String> {
    super::resolve_ui_path(node, path)?.ok_or_else(|| format!("NX node {path:?} was not found"))
}

fn optional_resolve(node: &NxNode, path: &str) -> Result<Option<NxNode>, String> {
    super::resolve_ui_path(node, path)
}

fn optional_child(node: &NxNode, path: &str) -> Result<Option<NxNode>, String> {
    node.resolve(path).map_err(|error| error.to_string())
}

fn children(node: &NxNode) -> Result<Vec<NxNode>, String> {
    node.children().map_err(|error| error.to_string())
}

fn string_child(node: &NxNode, path: &str) -> Option<String> {
    let node = optional_child(node, path).ok()??;
    match node.value().ok()? {
        NodeValue::String(value) if !value.trim().is_empty() => Some(value),
        _ => None,
    }
}

fn integer_child(node: &NxNode, path: &str) -> Option<i32> {
    let node = optional_child(node, path).ok()??;
    match node.value().ok()? {
        NodeValue::Integer(value) => i32::try_from(value).ok(),
        _ => None,
    }
}

fn is_town_map(map_archive: &NxArchive, map_id: i32) -> bool {
    if map_id < 0 {
        return false;
    }
    let map_path = format!("Map/Map{}/{map_id:09}.img/info/town", map_id / 100_000_000);
    integer_child(&map_archive.root(), &map_path).unwrap_or_default() != 0
}

fn integer_children(node: &NxNode, path: &str) -> Vec<i32> {
    let Ok(Some(list)) = optional_child(node, path) else {
        return Vec::new();
    };
    if let Ok(NodeValue::Integer(value)) = list.value()
        && let Ok(value) = i32::try_from(value)
    {
        return vec![value];
    }
    children(&list)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| match item.value().ok()? {
            NodeValue::Integer(value) => i32::try_from(value).ok(),
            _ => None,
        })
        .collect()
}

fn vector_child(node: &NxNode, path: &str) -> Option<(i32, i32)> {
    let node = optional_child(node, path).ok()??;
    match node.value().ok()? {
        NodeValue::Vector { x, y } => Some((x, y)),
        _ => None,
    }
}

pub(super) fn position_pin_frame(map_helper: &NxNode) -> Option<NxNode> {
    let pin = optional_child(map_helper, "curPos").ok()??;
    first_frame(&pin)
}

fn first_frame(node: &NxNode) -> Option<NxNode> {
    if node.bitmap().ok()?.is_some() {
        return Some(node.clone());
    }
    let mut frames = children(node).ok()?;
    frames.sort_by_key(|frame| frame.name().ok().and_then(|name| name.parse::<u32>().ok()));
    frames
        .into_iter()
        .find(|frame| frame.bitmap().ok().flatten().is_some())
}

fn draw_zipangu_routes(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    anchor_x: f32,
    anchor_y: f32,
    scale: f32,
    catalog: Option<&SearchCatalog>,
    query: &str,
) {
    let query = query.trim().to_lowercase();
    let Some(catalog) = catalog else {
        return;
    };
    for &(from, to) in ZIPANGU_ROUTES {
        let visible = |id| {
            catalog.entries.iter().any(|entry| {
                entry.map_id == id && (query.is_empty() || entry.match_rank(&query).is_some())
            })
        };
        if !visible(from) || !visible(to) {
            continue;
        }
        let Some(&(_, ax, ay)) = ZIPANGU_MAPS.iter().find(|&&(id, _, _)| id == from) else {
            continue;
        };
        let Some(&(_, bx, by)) = ZIPANGU_MAPS.iter().find(|&&(id, _, _)| id == to) else {
            continue;
        };
        let points = std::iter::once((ax, ay))
            .chain(zipangu_route_waypoints(from, to).iter().copied())
            .chain(std::iter::once((bx, by)))
            .collect::<Vec<_>>();
        for segment in points.windows(2) {
            let (x1, y1) = (
                anchor_x + segment[0].0 as f32 * scale,
                anchor_y + segment[0].1 as f32 * scale,
            );
            let (x2, y2) = (
                anchor_x + segment[1].0 as f32 * scale,
                anchor_y + segment[1].1 as f32 * scale,
            );
            let distance = (x2 - x1).hypot(y2 - y1);
            let steps = (distance / 7.0).ceil().max(1.0) as usize;
            for step in 0..steps {
                let t = step as f32 / steps as f32;
                let cx = (x1 + (x2 - x1) * t).round() as i32;
                let cy = (y1 + (y2 - y1) * t).round() as i32;
                for dy in -3i32..=3 {
                    for dx in -3i32..=3 {
                        if dx * dx + dy * dy > 9 {
                            continue;
                        }
                        let (x, y) = (cx + dx, cy + dy);
                        if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                            continue;
                        }
                        let index = (y as usize * width + x as usize) * 4;
                        let color = if dx * dx + dy * dy <= 4 {
                            [120, 218, 255, 255]
                        } else {
                            [31, 56, 79, 255]
                        };
                        pixels[index..index + 4].copy_from_slice(&color);
                    }
                }
            }
        }
    }
}

fn draw_zipangu_border(pixels: &mut [u8], width: usize, height: usize) {
    let (left, top, map_width, map_height) = (7, 33, 640, 470);
    let dark = [38, 52, 77, 255];
    let gold = [86, 154, 201, 255];
    for (offset, thickness, color) in [(0, 4, dark), (4, 2, gold), (6, 1, dark)] {
        let x = left + offset;
        let y = top + offset;
        let w = map_width - offset * 2;
        let h = map_height - offset * 2;
        fill_rect(pixels, width, height, x, y, w, thickness, color);
        fill_rect(
            pixels,
            width,
            height,
            x,
            y + h - thickness,
            w,
            thickness,
            color,
        );
        fill_rect(pixels, width, height, x, y, thickness, h, color);
        fill_rect(
            pixels,
            width,
            height,
            x + w - thickness,
            y,
            thickness,
            h,
            color,
        );
    }
}

fn zipangu_background() -> Result<Sprite, String> {
    static BACKGROUND: std::sync::OnceLock<Result<Sprite, String>> = std::sync::OnceLock::new();
    BACKGROUND
        .get_or_init(|| decode_zipangu_background(640, 470))
        .clone()
}

fn zipangu_background_high_resolution() -> Result<&'static Sprite, String> {
    static BACKGROUND: std::sync::OnceLock<Result<Sprite, String>> = std::sync::OnceLock::new();
    BACKGROUND
        .get_or_init(|| decode_zipangu_background(1280, 940))
        .as_ref()
        .map_err(Clone::clone)
}

fn decode_zipangu_background(width: usize, height: usize) -> Result<Sprite, String> {
    decode_zipangu_image(
        include_bytes!("../../assets/world-map-zipangu.png"),
        width,
        height,
        320.0,
        235.0,
    )
}

fn zipangu_overview_sprite() -> Result<Sprite, String> {
    static SPRITE: std::sync::OnceLock<Result<Sprite, String>> = std::sync::OnceLock::new();
    SPRITE
        .get_or_init(|| {
            decode_zipangu_image(
                include_bytes!("../../assets/world-map-zipangu-overview.png"),
                94,
                48,
                0.0,
                0.0,
            )
        })
        .clone()
}

fn highlight_zipangu_island(
    canvas: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    image: &Sprite,
    left: usize,
    top: usize,
) {
    // The scroll occupies the left side of the baked image; only tint the island.
    let island_start = image.width * 3 / 5;
    let alpha = |x: usize, y: usize| image.pixels[(y * image.width + x) * 4 + 3];
    for y in 0..image.height {
        for x in island_start..image.width {
            if left + x >= canvas_width || top + y >= canvas_height {
                continue;
            }
            let opacity = alpha(x, y);
            let near_island = (y.saturating_sub(1)..=(y + 1).min(image.height - 1)).any(|ny| {
                (x.saturating_sub(1).max(island_start)..=(x + 1).min(image.width - 1))
                    .any(|nx| alpha(nx, ny) > 96)
            });
            let strength = if opacity > 0 {
                u16::from(opacity) * 110 / 255
            } else if near_island {
                210
            } else {
                continue;
            };
            let index = ((top + y) * canvas_width + left + x) * 4;
            for (channel, yellow) in [30u16, 221, 255].into_iter().enumerate() {
                canvas[index + channel] = ((u16::from(canvas[index + channel]) * (255 - strength)
                    + yellow * strength)
                    / 255) as u8;
            }
        }
    }
}

fn decode_zipangu_image(
    bytes: &[u8],
    width: usize,
    height: usize,
    origin_x: f32,
    origin_y: f32,
) -> Result<Sprite, String> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let mut source = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut source)
        .map_err(|error| error.to_string())?;
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        _ => return Err("unsupported Zipangu image format".into()),
    };
    let mut pixels = vec![0; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            let sx = ((x as f32 + 0.5) * info.width as f32 / width as f32 - 0.5)
                .clamp(0.0, info.width.saturating_sub(1) as f32);
            let sy = ((y as f32 + 0.5) * info.height as f32 / height as f32 - 0.5)
                .clamp(0.0, info.height.saturating_sub(1) as f32);
            let (x0, y0) = (sx as usize, sy as usize);
            let (x1, y1) = (
                (x0 + 1).min(info.width as usize - 1),
                (y0 + 1).min(info.height as usize - 1),
            );
            let (fx, fy) = (sx - x0 as f32, sy - y0 as f32);
            let dst = (y * width + x) * 4;
            for channel in 0..4 {
                if channel == 3 && channels == 3 {
                    pixels[dst + channel] = 255;
                    continue;
                }
                let source_channel = if channel < 3 { 2 - channel } else { 3 };
                let get = |px: usize, py: usize| {
                    source[(py * info.width as usize + px) * channels + source_channel] as f32
                };
                let top = get(x0, y0) * (1.0 - fx) + get(x1, y0) * fx;
                let bottom = get(x0, y1) * (1.0 - fx) + get(x1, y1) * fx;
                pixels[dst + channel] = (top * (1.0 - fy) + bottom * fy).round() as u8;
            }
        }
    }
    Ok(Sprite {
        pixels,
        width,
        height,
        origin_x,
        origin_y,
    })
}

fn compose_high_resolution_zipangu(
    panel: &[u8],
    background: &[u8],
    width: usize,
    height: usize,
    artwork: &Sprite,
) -> Vec<u8> {
    const SCALE: usize = 2;
    let mut result = vec![0; width * height * SCALE * SCALE * 4];
    for y in 0..height {
        for x in 0..width {
            let source = (y * width + x) * 4;
            let original_background = (7..647).contains(&x)
                && (33..503).contains(&y)
                && panel[source..source + 4] == background[source..source + 4];
            for dy in 0..SCALE {
                for dx in 0..SCALE {
                    let target = ((y * SCALE + dy) * width * SCALE + x * SCALE + dx) * 4;
                    if original_background {
                        let art =
                            (((y - 33) * SCALE + dy) * artwork.width + (x - 7) * SCALE + dx) * 4;
                        result[target..target + 4].copy_from_slice(&artwork.pixels[art..art + 4]);
                    } else {
                        result[target..target + 4].copy_from_slice(&panel[source..source + 4]);
                    }
                }
            }
        }
    }
    result
}

fn sprite(node: &NxNode) -> Result<Sprite, String> {
    let bitmap = node
        .bitmap()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| {
            format!(
                "NX node {:?} is not a bitmap",
                node.name().unwrap_or_default()
            )
        })?;
    let (origin_x, origin_y) = optional_child(node, "origin")?
        .and_then(|origin| match origin.value().ok()? {
            NodeValue::Vector { x, y } => Some((x as f32, y as f32)),
            _ => None,
        })
        .unwrap_or((0.0, 0.0));
    Ok(Sprite {
        pixels: bitmap
            .decode_bgra_shared()
            .map_err(|error| error.to_string())?
            .to_vec(),
        width: usize::from(bitmap.width()),
        height: usize::from(bitmap.height()),
        origin_x,
        origin_y,
    })
}

fn blit(
    canvas: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    image: &Sprite,
    anchor_x: f32,
    anchor_y: f32,
    scale: f32,
) {
    blit_tinted(
        canvas,
        canvas_width,
        canvas_height,
        image,
        anchor_x,
        anchor_y,
        scale,
        [255, 255, 255],
    );
}

fn blit_tinted(
    canvas: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    image: &Sprite,
    anchor_x: f32,
    anchor_y: f32,
    scale: f32,
    tint_bgr: [u8; 3],
) {
    if image.width == 0 || image.height == 0 || scale <= 0.0 {
        return;
    }
    let draw_width = (image.width as f32 * scale).round().max(1.0) as usize;
    let draw_height = (image.height as f32 * scale).round().max(1.0) as usize;
    let left = (anchor_x - image.origin_x * scale).round() as i32;
    let top = (anchor_y - image.origin_y * scale).round() as i32;
    for y in 0..draw_height {
        let target_y = top + y as i32;
        if !(0..canvas_height as i32).contains(&target_y) {
            continue;
        }
        let source_y = (y * image.height / draw_height).min(image.height - 1);
        for x in 0..draw_width {
            let target_x = left + x as i32;
            if !(0..canvas_width as i32).contains(&target_x) {
                continue;
            }
            let source_x = (x * image.width / draw_width).min(image.width - 1);
            let source_index = (source_y * image.width + source_x) * 4;
            let target_index = (target_y as usize * canvas_width + target_x as usize) * 4;
            let alpha = u16::from(image.pixels[source_index + 3]);
            if alpha == 0 {
                continue;
            }
            let inverse = 255 - alpha;
            for channel in 0..3 {
                let source = u16::from(image.pixels[source_index + channel])
                    * u16::from(tint_bgr[channel])
                    / 255;
                canvas[target_index + channel] = ((source * alpha
                    + u16::from(canvas[target_index + channel]) * inverse)
                    / 255) as u8;
            }
            canvas[target_index + 3] =
                (alpha + u16::from(canvas[target_index + 3]) * inverse / 255).min(255) as u8;
        }
    }
}

fn fill_rect(
    canvas: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color: [u8; 4],
) {
    for target_y in y..y.saturating_add(height).min(canvas_height) {
        for target_x in x..x.saturating_add(width).min(canvas_width) {
            let index = (target_y * canvas_width + target_x) * 4;
            canvas[index..index + 4].copy_from_slice(&color);
        }
    }
}

fn draw_town_status_marker(
    canvas: &mut [u8],
    width: usize,
    height: usize,
    center_x: f32,
    center_y: f32,
    visited: bool,
) {
    let center_x = center_x.round() as i32;
    let center_y = center_y.round() as i32;
    let fill = if visited {
        [62, 142, 230, 255]
    } else {
        [160, 160, 160, 255]
    };
    for offset_y in -6..=6 {
        for offset_x in -6..=6 {
            let distance_squared = offset_x * offset_x + offset_y * offset_y;
            if distance_squared > 36 {
                continue;
            }
            let x = center_x + offset_x;
            let y = center_y + offset_y;
            if !(0..width as i32).contains(&x) || !(0..height as i32).contains(&y) {
                continue;
            }
            let color = if distance_squared >= 25 {
                [245, 245, 245, 255]
            } else {
                fill
            };
            let index = (y as usize * width + x as usize) * 4;
            canvas[index..index + 4].copy_from_slice(&color);
        }
    }
}

fn text_width(font: &Font, text: &str) -> f32 {
    super::ui_foundation::measure_text(font, text, 14.0)
}

fn fit_text(font: &Font, text: &str, width: f32) -> String {
    super::ui_foundation::ellipsize(font, text, 14.0, width)
}

fn draw_text_color(
    canvas: &mut [u8],
    width: usize,
    height: usize,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    color: [u8; 3],
) {
    super::draw_dialogue_text(
        font,
        canvas,
        width,
        height,
        text,
        x.round() as i32,
        y.round() as i32,
        14.0,
        width.saturating_sub(x.max(0.0) as usize),
        height.saturating_sub(y.max(0.0) as usize),
        color,
    );
}

fn draw_shadowed_text_color(
    canvas: &mut [u8],
    width: usize,
    height: usize,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    color: [u8; 3],
) {
    draw_text_color(
        canvas,
        width,
        height,
        font,
        text,
        x + 1.0,
        y + 1.0,
        [0, 0, 0],
    );
    draw_text_color(canvas, width, height, font, text, x, y, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_hits_follow_visible_pixels_inside_scaled_bounds() {
        let link = LinkHit {
            bounds: HitRect {
                x: 100.0,
                y: 200.0,
                width: 20.0,
                height: 20.0,
            },
            target: "WorldMap000".into(),
            alpha: vec![255, 0, 0, 0],
            width: 2,
            height: 2,
        };

        assert!(link.contains(101.0, 201.0));
        assert!(!link.contains(111.0, 201.0));
        assert!(!link.contains(99.0, 201.0));
    }

    #[test]
    fn finds_substrings_in_map_names_and_marker_aliases() {
        let entry = SearchEntry {
            map_id: 105_040_100,
            title: "Hunting Ground in the Deep Forest I".into(),
            title_key: "hunting ground in the deep forest i".into(),
            description_key: "sleepywood dungeon".into(),
            map_id_key: "105040100".into(),
            marker_map_count: 1,
            world_map: "WorldMap012".into(),
        };
        assert_eq!(entry.match_rank("deep forest"), Some(2));
        assert_eq!(entry.match_rank("hunting ground"), Some(1));
        assert_eq!(entry.match_rank("sleepywood"), Some(4));
        assert_eq!(entry.match_rank("105040100"), Some(3));
        assert_eq!(entry.match_rank("perion"), None);
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn search_indexes_full_map_names_from_local_assets() {
        let root = std::path::PathBuf::from(std::env::var("OPENSTORY_DATA_DIR").unwrap());
        let map = NxArchive::open(root.join("Map.nx")).unwrap();
        let strings = NxArchive::open(root.join("String.nx")).unwrap();
        let catalog = load_search_catalog(&map, &strings).unwrap();
        assert_eq!(catalog.region_for_map(100_000_000), Some("WorldMap010"));
        assert_eq!(catalog.region_for_map(105_040_100), Some("WorldMap012"));
        assert_eq!(catalog.region_for_map(801_000_000), Some(ZIPANGU_WORLD_MAP));
        for &(id, _, _) in ZIPANGU_MAPS {
            assert_eq!(catalog.region_for_map(id), Some(ZIPANGU_WORLD_MAP));
        }
        for id in [105_040_100, 105_040_200] {
            let entry = catalog
                .entries
                .iter()
                .find(|entry| entry.map_id == id)
                .unwrap();
            assert!(entry.title.starts_with("Hunting Ground in the Deep Forest"));
            assert!(entry.match_rank("deep forest").is_some());
            assert!(entry.match_rank(&entry.title.to_lowercase()).is_some());
            assert_eq!(entry.world_map, "WorldMap012");
        }
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn zipangu_markers_cover_connected_portal_destinations() {
        let root = std::path::PathBuf::from(std::env::var("OPENSTORY_DATA_DIR").unwrap());
        let map = NxArchive::open(root.join("Map.nx")).unwrap();
        let expected: HashSet<i32> = ZIPANGU_MAPS.iter().map(|&(id, _, _)| id).collect();
        let expected_routes: HashSet<(i32, i32)> = ZIPANGU_ROUTES
            .iter()
            .map(|&(a, b)| (a.min(b), a.max(b)))
            .collect();
        let mut actual_routes = HashSet::new();
        let mut visited = HashSet::from([800_000_000, 801_000_000]);
        let mut pending = vec![800_000_000, 801_000_000];
        while let Some(id) = pending.pop() {
            let path = format!("Map/Map8/{id:09}.img/portal");
            let Some(portals) = optional_resolve(&map.root(), &path).unwrap() else {
                continue;
            };
            for portal in children(&portals).unwrap() {
                let Some(target) = integer_child(&portal, "tm") else {
                    continue;
                };
                if target != id && expected.contains(&target) {
                    actual_routes.insert((id.min(target), id.max(target)));
                }
                if (800_000_000..810_000_000).contains(&target)
                    && optional_resolve(&map.root(), &format!("Map/Map8/{target:09}.img"))
                        .unwrap()
                        .is_some()
                    && visited.insert(target)
                {
                    pending.push(target);
                }
            }
        }
        assert_eq!(visited, expected);
        assert_eq!(actual_routes, expected_routes);
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn zipangu_panel_has_clickable_markers_and_overview_link() {
        let root = std::path::PathBuf::from(std::env::var("OPENSTORY_DATA_DIR").unwrap());
        let map = NxArchive::open(root.join("Map.nx")).unwrap();
        let ui = NxArchive::open(root.join("UI.nx")).unwrap();
        let strings = NxArchive::open(root.join("String.nx")).unwrap();
        let catalog = load_search_catalog(&map, &strings).unwrap();
        let font = Font::from_bytes(
            include_bytes!("../../assets/fonts/Roboto-Regular.ttf").as_slice(),
            fontdue::FontSettings::default(),
        )
        .unwrap();
        let panel = render(
            &map,
            &ui,
            801_000_000,
            None,
            true,
            "",
            0,
            "",
            false,
            false,
            Some(&catalog),
            0,
            None,
            None,
            None,
            &HashSet::new(),
            &strings,
            &font,
        )
        .unwrap();
        assert_eq!(panel.map_path, ZIPANGU_WORLD_MAP);
        assert_eq!(panel.texture_width, panel.width * 2);
        assert_eq!(panel.texture_height, panel.height * 2);
        assert_eq!(
            panel.pixels.len(),
            (panel.texture_width * panel.texture_height * 4) as usize
        );
        // An unadorned section of the map retains detail within one logical pixel.
        let stride = panel.texture_width as usize * 4;
        assert!((100..300).any(|y| (30..300).any(|x| {
            let i = (y * 2) * stride + (x * 2) * 4;
            panel.pixels[i..i + 4] != panel.pixels[i + 4..i + 8]
        })));
        assert_eq!(panel.markers.len(), ZIPANGU_MAPS.len());
        assert!(
            panel
                .markers
                .iter()
                .any(|marker| marker.map_id == 801_000_000
                    && marker.is_town
                    && marker.bounds.width > 0.0)
        );
        let overview = render(
            &map,
            &ui,
            801_000_000,
            Some("WorldMap"),
            true,
            "",
            0,
            "",
            false,
            false,
            Some(&catalog),
            0,
            None,
            None,
            None,
            &HashSet::new(),
            &strings,
            &font,
        )
        .unwrap();
        assert_eq!(overview.texture_width, overview.width);
        assert_eq!(overview.texture_height, overview.height);
        let link = overview
            .links
            .iter()
            .find(|link| link.target == ZIPANGU_WORLD_MAP)
            .unwrap();
        assert!(link.contains(
            link.bounds.x + link.bounds.width / 2.0,
            link.bounds.y + link.bounds.height / 2.0
        ));
        assert_eq!(
            overview
                .links
                .iter()
                .find(|other| other.contains(
                    link.bounds.x + link.bounds.width / 2.0,
                    link.bounds.y + link.bounds.height / 2.0
                ))
                .unwrap()
                .target,
            ZIPANGU_WORLD_MAP
        );
    }

    #[test]
    fn town_reply_consumes_unindexed_rows_and_duplicates() {
        let now = Instant::now();
        let mut state = State {
            town_query_pending: true,
            town_query_sent_at: Some(now),
            ..State::default()
        };
        assert!(state.consume_visited_town_reply(
            "Visited towns (use @town <name or map ID> to travel):",
            now
        ));
        let row = "Unindexed destination (map ID 101000100)";
        assert!(state.consume_visited_town_reply(row, now));
        let late = now + TOWN_QUERY_IDLE_TIMEOUT + Duration::from_millis(100);
        assert!(state.consume_visited_town_reply(row, late));
        assert_eq!(state.visited_towns, HashSet::from([101_000_100]));
        assert!(!state.consume_visited_town_reply(
            row,
            late + TOWN_QUERY_LATE_REPLY_WINDOW + Duration::from_millis(100)
        ));
    }

    #[test]
    fn town_refresh_keeps_cached_destinations_while_rows_arrive() {
        let now = Instant::now();
        let mut state = State {
            visited_towns: HashSet::from([101_000_100]),
            town_query_pending: true,
            town_query_sent_at: Some(now),
            town_cache_ready: true,
            ..State::default()
        };
        assert!(state.consume_visited_town_reply("Visited towns:", now));
        assert!(state.visited_towns.contains(&101_000_100));
        assert!(state.consume_visited_town_reply("Town (map ID 102000000)", now));
        assert_eq!(
            state.visited_towns,
            HashSet::from([101_000_100, 102_000_000])
        );
        assert!(state.consume_visited_town_reply("You have not visited any towns yet.", now));
        assert!(state.visited_towns.is_empty());
    }

    #[test]
    fn town_reply_only_consumes_list_content_during_a_query() {
        let now = Instant::now();
        let row = "Town (map ID 101000100)";
        let mut state = State::default();
        assert!(!state.consume_visited_town_reply(row, now));
        state.town_query_pending = true;
        state.town_query_sent_at = Some(now);
        assert!(!state.consume_visited_town_reply(row, now));
        assert!(state.consume_visited_town_reply("Visited towns:", now));
        assert!(!state.consume_visited_town_reply(
            "Several visited towns match that name. Use a map ID:",
            now
        ));
        assert!(!state.consume_visited_town_reply("Town (map ID invalid)", now));
        assert!(state.consume_visited_town_reply("You have not visited any towns yet.", now));
        assert!(!state.consume_visited_town_reply(row, now));
    }

    #[test]
    fn marked_route_survives_close_and_navigation_until_cleared() {
        let marker = MarkerHit {
            bounds: HitRect {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
            map_id: 200_000_000,
            map_ids: vec![200_000_000, 200_000_001],
            title: String::new(),
            description: String::new(),
            is_town: false,
            path: None,
        };
        let mut state = State {
            open: true,
            map_path: Some("WorldMap020".into()),
            ..State::default()
        };
        state.toggle_route(&marker);
        state.map_path = Some("WorldMap".into());
        assert!(!state.escape());
        assert_eq!(state.selected_route_map_id, Some(200_000_000));
        state.toggle_route(&marker);
        assert_eq!(state.selected_route_map_id, None);
    }

    #[test]
    fn escape_cancels_search_then_closes_map() {
        let mut state = State {
            open: true,
            search_focused: true,
            search_query: "ell".into(),
            parent_map: Some("WorldMap".into()),
            ..State::default()
        };
        state.schedule_search();
        assert!(state.escape());
        assert!(state.open && state.search_open);
        assert!(!state.search_focused);
        assert!(state.search_query.is_empty());
        assert!(state.search_applied_query.is_empty());
        assert!(state.search_due_at.is_none());
        assert!(!state.escape());
        assert!(!state.open);
    }
}
