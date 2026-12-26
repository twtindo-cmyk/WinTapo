use crate::i18n::Lang;
use std::borrow::Cow;
use tapo_core::Camera;
#[derive(Default)]
pub struct Catalog {
    pub cameras: Vec<Camera>,
    pub demo: bool,
    pub query: String,
    pub page: usize,
    pub selected: Option<String>,
    pub filtered: Vec<usize>,
}

impl Catalog {
    pub fn additions(&self, next: &[Camera]) -> usize {
        let known: std::collections::HashSet<_> =
            self.cameras.iter().map(|c| c.id.as_str()).collect();
        next.iter()
            .filter(|c| !known.contains(c.id.as_str()))
            .count()
    }

    pub fn replace(&mut self, mut cameras: Vec<Camera>, size: usize) {
        cameras.sort_by_cached_key(|c| (c.online == Some(false), natural_key(&c.name)));
        self.cameras = cameras;
        if self
            .selected
            .as_deref()
            .is_some_and(|id| !self.cameras.iter().any(|c| c.id == id))
        {
            self.selected = None;
        }
        self.apply_filter(size);
    }

    pub fn apply_filter(&mut self, size: usize) {
        let q = self.query.trim().to_lowercase();
        self.filtered = self
            .cameras
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                q.is_empty()
                    || c.name.to_lowercase().contains(&q)
                    || c.model.to_lowercase().contains(&q)
                    || (self.demo && self.name(c, Lang::EnGb).to_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect();
        self.page = self.page.min(self.pages(size).saturating_sub(1));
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
        self.filtered.len().div_ceil(size).max(1)
    }
    pub fn focus(&mut self, id: Option<String>, size: usize) {
        if let Some(ref id) = id {
            if let Some(n) = self
                .filtered
                .iter()
                .position(|&k| &self.cameras[k].id == id)
            {
                self.page = n / size;
            } else {
                return;
            }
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
        self.filtered
            .iter()
            .skip(self.page * size)
            .take(size)
            .copied()
            .collect()
    }
}
fn natural_key(name: &str) -> (String, usize) {
    let clean = name.trim();
    let prefix = clean.trim_end_matches(|c: char| c.is_ascii_digit());
    (
        prefix.to_lowercase(),
        clean[prefix.len()..].parse().unwrap_or(0),
    )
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
                online: Some(false),
                shared: false,
                ptz: false,
            },
            Camera {
                id: "unk-a".into(),
                name: "Charlie".into(),
                model: "C200".into(),
                online: None,
                shared: false,
                ptz: true,
            },
            Camera {
                id: "on-b".into(),
                name: "Delta".into(),
                model: "C500".into(),
                online: Some(true),
                shared: false,
                ptz: true,
            },
            Camera {
                id: "on-a".into(),
                name: "Alpha".into(),
                model: "C520WS".into(),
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
