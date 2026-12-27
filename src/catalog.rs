use crate::{i18n::Lang, visibility};
use std::{
    borrow::Cow,
    collections::{BTreeSet, HashSet},
};
use tapo_core::Camera;
#[derive(Default)]
pub struct Catalog {
    pub cameras: Vec<Camera>,
    pub demo: bool,
    pub query: String,
    pub page: usize,
    pub selected: Option<String>,
    /// The sidebar stays searchable while the grid shows just these cameras.
    pub picked: HashSet<String>,
    pub hidden: BTreeSet<String>,
    /// Custom ordering of SHA-256 digests shared by sidebar and grid.
    pub order: Vec<String>,
    pub shown: usize,
    pub filtered: Vec<usize>,
    tiles: Vec<usize>,
}

impl Catalog {
    pub fn additions(&self, next: &[Camera]) -> usize {
        let known: std::collections::HashSet<_> =
            self.cameras.iter().map(|c| c.id.as_str()).collect();
        next.iter()
            .filter(|c| !known.contains(c.id.as_str()))
            .count()
    }

    pub fn replace(&mut self, cameras: Vec<Camera>, size: usize) {
        self.cameras = cameras;
        self.resort(size);
    }

    pub fn resort(&mut self, size: usize) {
        let rank: std::collections::HashMap<&str, usize> = self
            .order
            .iter()
            .enumerate()
            .map(|(i, h)| (h.as_str(), i))
            .collect();
        self.cameras.sort_by_cached_key(|c| {
            let r = rank
                .get(visibility::key(&c.id).as_str())
                .copied()
                .unwrap_or(usize::MAX);
            (c.online == Some(false), r, natural_key(&c.name))
        });
        self.apply_filter(size);
    }

    /// Swap two cameras in the persistent order (shared by sidebar & grid).
    pub fn swap_order(&mut self, id_a: &str, id_b: &str, size: usize) -> bool {
        if id_a == id_b {
            return false;
        }
        let ka = visibility::key(id_a);
        let kb = visibility::key(id_b);
        if !self.cameras.iter().any(|c| c.id == id_a) || !self.cameras.iter().any(|c| c.id == id_b)
        {
            return false;
        }
        for c in &self.cameras {
            let k = visibility::key(&c.id);
            if !self.order.contains(&k) {
                self.order.push(k);
            }
        }
        let (Some(ia), Some(ib)) = (
            self.order.iter().position(|h| h == &ka),
            self.order.iter().position(|h| h == &kb),
        ) else {
            return false;
        };
        self.order.swap(ia, ib);
        self.resort(size);
        true
    }

    pub fn is_hidden(&self, id: &str) -> bool {
        !self.hidden.is_empty() && self.hidden.contains(&visibility::key(id))
    }

    pub fn apply_filter(&mut self, size: usize) {
        let q = self.query.trim().to_lowercase();
        self.filtered.clear();
        self.tiles.clear();
        self.shown = 0;
        let mut focused = false;
        for (i, c) in self.cameras.iter().enumerate() {
            if self.is_hidden(&c.id) {
                continue;
            }
            self.shown += 1;
            focused |= self.selected.as_ref() == Some(&c.id);
            if self.picked.contains(&c.id) {
                self.tiles.push(i);
            }
            if q.is_empty()
                || c.name.to_lowercase().contains(&q)
                || matches_camera_details(c, &q)
                || (self.demo && self.name(c, Lang::EnGb).to_lowercase().contains(&q))
            {
                self.filtered.push(i);
            }
        }
        if !focused {
            self.selected = None;
        }
        if self.tiles.len() != self.picked.len() {
            self.picked = self
                .tiles
                .iter()
                .map(|&i| self.cameras[i].id.clone())
                .collect();
        }
        self.page = self.page.min(self.pages(size).saturating_sub(1));
    }

    pub fn clear_selection(&mut self, size: usize) {
        self.picked.clear();
        self.selected = None;
        self.page = 0;
        self.apply_filter(size);
    }

    pub fn toggle_pick(&mut self, id: &str, size: usize) {
        if !self.cameras.iter().any(|c| c.id == id) || self.is_hidden(id) {
            return;
        }
        if let Some(focused) = self.selected.take() {
            self.picked.insert(focused);
        }
        let adding = !self.picked.remove(id);
        if adding {
            self.picked.insert(id.to_owned());
        }
        if self.picked.is_empty() {
            self.page = 0;
        }
        self.apply_filter(size);
        if adding {
            self.page_for(id, size);
        }
    }

    fn grid(&self) -> &[usize] {
        if self.picked.is_empty() {
            &self.filtered
        } else {
            &self.tiles
        }
    }

    /// Auto-fit a selection without overwriting the user's normal grid size.
    pub fn capacity(&self, size: usize) -> usize {
        if self.picked.is_empty() {
            size
        } else {
            9
        }
    }

    fn page_for(&mut self, id: &str, size: usize) {
        if let Some(n) = self.grid().iter().position(|&i| self.cameras[i].id == id) {
            self.page = n / self.capacity(size);
        }
    }
    /// The account owner's names are never translated. Demo labels have
    /// aliases in both languages so a switch cannot evict a search result.
    pub fn name<'a>(&self, c: &'a Camera, lang: Lang) -> Cow<'a, str> {
        if self.demo && lang == Lang::EnGb {
            const ROOMS: [&str; 12] = [
                "Front porch",
                "Living room",
                "Garage",
                "Kitchen",
                "Back garden",
                "Study",
                "Side door",
                "Balcony",
                "Hallway",
                "Dining room",
                "Front gate",
                "Store room",
            ];
            if let Some(i) =
                c.id.strip_prefix("demo-")
                    .and_then(|n| n.parse::<usize>().ok())
            {
                let room = ROOMS[i % ROOMS.len()];
                return if i < ROOMS.len() {
                    Cow::Borrowed(room)
                } else {
                    Cow::Owned(format!("Floor {} · {}", 1 + i / ROOMS.len(), room))
                };
            }
        }
        Cow::Borrowed(&c.name)
    }
    pub fn pages(&self, size: usize) -> usize {
        self.grid().len().div_ceil(self.capacity(size)).max(1)
    }
    pub fn focus(&mut self, id: Option<String>, size: usize) {
        if let Some(ref id) = id {
            if !self.picked.contains(id)
                && !self.filtered.iter().any(|&k| &self.cameras[k].id == id)
            {
                return;
            }
            if !self.picked.contains(id) {
                self.picked.clear();
            }
            self.page_for(id, size);
        }
        self.selected = id;
    }
    pub fn visible(&self, size: usize) -> Vec<usize> {
        if let Some(id) = self.selected.as_deref() {
            return self
                .cameras
                .iter()
                .position(|c| c.id == id)
                .into_iter()
                .collect();
        }
        let size = self.capacity(size);
        self.grid()
            .iter()
            .skip(self.page * size)
            .take(size)
            .copied()
            .collect()
    }
}
fn matches_camera_details(camera: &Camera, query: &str) -> bool {
    // An explicit revision can supersede the suffix in the raw relay model.
    let model = camera.model_name();
    let mut displayed = if camera.model.trim().starts_with("Tapo ") {
        format!("Tapo {model}")
    } else {
        model.to_owned()
    };
    if let Some(version) = &camera.hardware_version {
        displayed.push(' ');
        displayed.push_str(version);
    }
    displayed.to_lowercase().contains(query)
}

fn natural_key(name: &str) -> (String, usize) {
    let clean = name.trim();
    let prefix = clean.trim_end_matches(|c: char| c.is_ascii_digit());
    (
        prefix.to_lowercase(),
        clean[prefix.len()..].parse().unwrap_or(0),
    )
}

pub fn demo_scene(id: &str) -> usize {
    // The demo has twelve cameras and six scenes. Give the first sorted
    // page six different pictures and keep each one stable across view changes.
    const SCENES: [usize; 12] = [0, 1, 2, 3, 4, 5, 0, 4, 1, 3, 0, 5];
    let index: usize = id.trim_start_matches("demo-").parse().unwrap_or(0);
    SCENES[index % SCENES.len()]
}

pub fn demo_cameras(n: usize) -> Vec<Camera> {
    const ROOMS: [(&str, &str); 12] = [
        ("Teras depan", "C500"),
        ("Ruang tamu", "C200"),
        ("Garasi", "C500"),
        ("Dapur", "C100"),
        ("Taman belakang", "C500"),
        ("Ruang kerja", "C200"),
        ("Pintu samping", "C100"),
        ("Balkon", "C500"),
        ("Lorong", "C200"),
        ("Ruang makan", "C100"),
        ("Pagar", "C500"),
        ("Gudang", "C200"),
    ];
    (0..n)
        .map(|i| {
            let (room, model) = ROOMS[i % ROOMS.len()];
            let name = if i < ROOMS.len() {
                room.to_owned()
            } else {
                format!("Lantai {} · {}", 1 + i / ROOMS.len(), room)
            };
            Camera {
                id: format!("demo-{i}"),
                name,
                model: format!("Tapo {model}"),
                hardware_version: Some(
                    match model {
                        "C500" => "1.0",
                        "C200" => "3.0",
                        _ => "5.0",
                    }
                    .into(),
                ),
                online: Some(true),
                shared: false,
                ptz: model != "C100",
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revision_search_follows_the_visible_version_without_altering_the_model() {
        let mut c = demo_cameras(1).remove(0);
        c.model = "Tapo C500 1.0".into();
        c.hardware_version = Some("1.20".into());
        assert!(matches_camera_details(&c, "tapo c500"));
        assert!(matches_camera_details(&c, "c500 1.20"));
        assert!(matches_camera_details(&c, "1.20"));
        assert!(!matches_camera_details(&c, "1.0"));
        assert_eq!(c.model, "Tapo C500 1.0");
    }

    #[test]
    fn default_demo_grid_uses_six_different_scenes() {
        let mut catalog = Catalog::default();
        catalog.replace(demo_cameras(12), 6);
        let scenes: HashSet<_> = catalog
            .visible(6)
            .into_iter()
            .map(|i| demo_scene(&catalog.cameras[i].id))
            .collect();
        assert_eq!(scenes, HashSet::from([0, 1, 2, 3, 4, 5]));
    }

    #[test]
    fn swap_order_persists_across_sync() {
        let mut c = Catalog::default();
        let cams = demo_cameras(4);
        c.replace(cams.clone(), 6);
        let first = c.cameras[0].id.clone();
        let third = c.cameras[2].id.clone();
        assert!(c.swap_order(&first, &third, 6));
        assert_eq!(c.cameras[0].id, third);
        assert_eq!(c.cameras[2].id, first);
        // Simulate sync returning cameras in arbitrary order plus a new camera.
        let mut next = cams;
        next.reverse();
        next.push(Camera {
            id: "demo-new".into(),
            name: "AAA New Camera".into(),
            model: "Tapo C200".into(),
            hardware_version: None,
            online: Some(true),
            shared: false,
            ptz: true,
        });
        c.replace(next, 6);
        assert_eq!(c.cameras[0].id, third);
        assert_eq!(c.cameras[2].id, first);
        // Newly added online camera lands after custom-ordered online cameras.
        assert_eq!(c.cameras.last().unwrap().id, "demo-new");
    }

    #[test]
    fn picks_are_independent_of_search_and_survive_sync() {
        let mut c = Catalog::default();
        let mut cams = demo_cameras(8);
        c.replace(cams.clone(), 1);
        for id in ["demo-0", "demo-2", "demo-3", "demo-4"] {
            c.toggle_pick(id, 1);
        }
        assert_eq!(c.visible(1).len(), 4);
        assert_eq!(c.pages(1), 1);
        c.query = "C200".into();
        c.apply_filter(1);
        assert_eq!(c.visible(1).len(), 4);
        assert!(c
            .filtered
            .iter()
            .all(|&i| c.cameras[i].model.contains("C200")));
        c.toggle_pick("demo-2", 1);
        c.toggle_pick("demo-3", 1);
        cams[0].name = "Renamed".into();
        cams.reverse();
        c.replace(cams, 1);
        let ids: HashSet<_> = c
            .visible(1)
            .iter()
            .map(|&i| c.cameras[i].id.as_str())
            .collect();
        assert_eq!(ids, HashSet::from(["demo-0", "demo-4"]));
        c.focus(Some("demo-4".into()), 1);
        assert_eq!(c.visible(1).len(), 1);
        c.focus(None, 1);
        assert_eq!(c.visible(1).len(), 2);
        c.replace(demo_cameras(2), 1);
        assert_eq!(c.picked, HashSet::from(["demo-0".to_owned()]));
        c.clear_selection(1);
        assert_eq!(c.pages(1), 1);
    }

    #[test]
    fn hiding_excludes_focus_grid_and_search_by_id() {
        let mut c = Catalog::default();
        let mut cams = demo_cameras(3);
        cams[0].name = cams[1].name.clone();
        c.replace(cams.clone(), 6);
        c.focus(Some("demo-0".into()), 6);
        c.toggle_pick("demo-1", 6);
        c.focus(Some("demo-0".into()), 6);
        c.hidden.insert(visibility::key("demo-0"));
        c.apply_filter(6);
        assert!(c.selected.is_none());
        assert_eq!(c.picked.len(), 1);
        assert_eq!(c.cameras[c.visible(6)[0]].id, "demo-1");
        c.clear_selection(6);
        cams[0].name = "Renamed".into();
        c.replace(cams, 6);
        c.query = "renamed".into();
        c.apply_filter(6);
        c.toggle_pick("demo-0", 6);
        c.focus(Some("demo-0".into()), 6);
        assert!(c.visible(6).is_empty());
        assert_eq!(c.shown, 2);
        c.hidden.clear();
        c.apply_filter(6);
        assert_eq!(c.visible(6).len(), 1);
        assert_eq!(c.shown, 3);
    }

    #[test]
    fn picks_beyond_nine_are_paged_and_shrink_cleanly() {
        let mut c = Catalog::default();
        c.replace(demo_cameras(16), 4);
        let ids: Vec<_> = c.cameras.iter().map(|camera| camera.id.clone()).collect();
        for id in &ids[..11] {
            c.toggle_pick(id, 4);
        }
        assert_eq!((c.page, c.pages(4), c.visible(4).len()), (1, 2, 2));
        c.toggle_pick(&ids[10], 4);
        c.toggle_pick(&ids[9], 4);
        assert_eq!((c.page, c.pages(4), c.visible(4).len()), (0, 1, 9));
        c.clear_selection(4);
        assert_eq!(c.visible(4).len(), 4);
    }
    #[test]
    fn sync_detects_new_ids_even_when_the_account_size_is_unchanged() {
        let mut c = Catalog::default();
        c.replace(demo_cameras(6), 6);
        c.focus(Some("demo-1".into()), 6);
        let mut next = demo_cameras(7);
        next[1].name = "Renamed".into();
        next[6].model = "New model".into();
        next.remove(0);
        assert_eq!(c.additions(&next), 1);
        c.replace(next.clone(), 6);
        assert_eq!(c.additions(&next), 0);
        assert_eq!(c.selected.as_deref(), Some("demo-1"));
        assert!(c.cameras.iter().any(|cam| cam.id == "demo-6"));
        assert_eq!(c.additions(&demo_cameras(8)), 2);
    }
    #[test]
    fn translation_preserves_camera_identity_filter_and_page() {
        let mut c = Catalog {
            demo: true,
            ..Default::default()
        };
        c.replace(demo_cameras(101), 6);
        c.query = "living room".into();
        c.apply_filter(6);
        assert_eq!(c.filtered.len(), 9);
        c.focus(Some("demo-1".into()), 6);
        let page = c.page;
        let cam = &c.cameras[c.visible(6)[0]];
        assert_eq!(c.name(cam, Lang::Id), "Ruang tamu");
        assert_eq!(c.name(cam, Lang::EnGb), "Living room");
        assert_eq!(c.page, page);
        c.demo = false;
        assert_eq!(c.name(cam, Lang::EnGb), "Ruang tamu");
    }
    #[test]
    fn large_account_bounded_views() {
        let mut c = Catalog::default();
        for n in [0, 1, 5, 6, 7, 19, 101, 1007] {
            for size in [1, 4, 6, 9] {
                c.replace(demo_cameras(n), size);
                let mut ids = std::collections::HashSet::new();
                for page in 0..c.pages(size) {
                    c.page = page;
                    let v = c.visible(size);
                    assert!(v.len() <= size);
                    for i in v {
                        assert!(ids.insert(i));
                    }
                }
                assert_eq!(ids.len(), n);
            }
        }
    }
    #[test]
    fn search_refresh_and_focus_follow_the_id() {
        let mut c = Catalog::default();
        c.replace(demo_cameras(48), 6);
        c.focus(Some("demo-42".into()), 6);
        c.replace(demo_cameras(104), 6);
        assert_eq!(c.cameras[c.visible(6)[0]].id, "demo-42");
        c.replace(demo_cameras(5), 6);
        assert!(c.selected.is_none());
        c.query = "c100".to_owned();
        c.apply_filter(6);
        assert_eq!(c.visible(6).len(), 1);
        assert!(!c.cameras[c.visible(6)[0]].ptz);
    }
    #[test]
    fn offline_cameras_sort_after_online_and_unknown_preserving_focus() {
        let mut cams = vec![
            Camera {
                id: "off-a".into(),
                name: "Beta".into(),
                model: "C100".into(),
                hardware_version: None,
                online: Some(false),
                shared: false,
                ptz: false,
            },
            Camera {
                id: "unk-a".into(),
                name: "Charlie".into(),
                model: "C200".into(),
                hardware_version: None,
                online: None,
                shared: false,
                ptz: true,
            },
            Camera {
                id: "on-b".into(),
                name: "Delta".into(),
                model: "C500".into(),
                hardware_version: None,
                online: Some(true),
                shared: false,
                ptz: true,
            },
            Camera {
                id: "on-a".into(),
                name: "Alpha".into(),
                model: "C520WS".into(),
                hardware_version: None,
                online: Some(true),
                shared: true,
                ptz: true,
            },
        ];
        let mut cat = Catalog::default();
        cat.replace(cams.clone(), 6);
        let order: Vec<_> = cat.cameras.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(order, vec!["on-a", "unk-a", "on-b", "off-a"]);
        cat.focus(Some("off-a".into()), 6);
        // Changing online status keeps selection attached to the same camera id.
        cams[0].online = Some(true);
        cat.replace(cams, 6);
        assert_eq!(cat.selected.as_deref(), Some("off-a"));
        let order: Vec<_> = cat.cameras.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(order, vec!["on-a", "off-a", "unk-a", "on-b"]);
    }
}
