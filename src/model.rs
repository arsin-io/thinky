use gpui::{Bounds, Pixels, Point, point, px};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type Pos = Point<Pixels>;
pub type Rect = Bounds<Pixels>;
pub fn pos(x: f32, y: f32) -> Pos {
    point(px(x), px(y))
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Camera {
    pub origin: Pos,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            origin: Pos::default(),
            zoom: 1.,
        }
    }
}

impl Camera {
    pub fn screen(self, world: Pos, viewport: Pos) -> Pos {
        viewport + (world - self.origin) * self.zoom
    }
    pub fn world(self, screen: Pos, viewport: Pos) -> Pos {
        self.origin + (screen - viewport) / self.zoom
    }
    pub fn zoom_at(&mut self, zoom: f32, cursor: Pos, viewport: Pos) {
        let anchor = self.world(cursor, viewport);
        self.zoom = zoom.clamp(0.1, 8.);
        self.origin = anchor - (cursor - viewport) / self.zoom;
    }
    pub fn project(self, r: Rect, viewport: Pos) -> Rect {
        Rect::new(
            self.screen(r.origin, viewport),
            r.size.map(|n| n * self.zoom),
        )
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Content {
    Rectangle,
    Image { asset: Uuid },
    Text { text: String },
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Object {
    pub id: Uuid,
    pub bounds: Rect,
    pub content: Content,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Document {
    pub objects: Vec<Object>,
    #[serde(default)]
    pub connections: Vec<crate::connections::Connection>,
}

impl Document {
    pub fn insert(&mut self, bounds: Rect, content: Content) -> Uuid {
        let id = Uuid::new_v4();
        self.objects.push(Object {
            id,
            bounds,
            content,
        });
        id
    }
    pub fn object(&self, id: Uuid) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }
    pub fn hit(&self, world: Pos) -> Option<&Object> {
        self.objects
            .iter()
            .rev()
            .find(|o| o.bounds.contains(&world))
    }
    pub fn remove(&mut self, id: Uuid) {
        self.connections
            .retain(|c| c.id != id && c.source.object != id && c.target.object != id);
        self.objects.retain(|o| o.id != id);
    }
}

#[derive(Serialize, Deserialize)]
pub struct Workspace {
    pub id: Uuid,
    pub name: String,
    #[serde(default = "open_by_default")]
    pub open: bool,
    pub document: Document,
    pub camera: Camera,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "Untitled".into(),
            open: true,
            document: Document::default(),
            camera: Camera::default(),
        }
    }
}

fn open_by_default() -> bool {
    true
}

#[derive(Serialize, Deserialize)]
pub struct Book {
    pub version: u32,
    #[serde(default)]
    pub active: Option<Uuid>,
    pub workspaces: Vec<Workspace>,
}
impl Default for Book {
    fn default() -> Self {
        Self {
            version: 1,
            active: None,
            workspaces: Vec::new(),
        }
    }
}
impl Book {
    pub fn current(&self) -> Option<&Workspace> {
        self.active
            .and_then(|id| self.workspaces.iter().find(|w| w.id == id && w.open))
    }
    pub fn current_mut(&mut self) -> Option<&mut Workspace> {
        self.active
            .and_then(|id| self.workspaces.iter_mut().find(|w| w.id == id && w.open))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchored_zoom_and_round_trip() {
        let mut camera = Camera {
            origin: pos(-170., 843.),
            zoom: 2.8,
        };
        let p = pos(217., 73.);
        for offset in [pos(7., 39.), pos(31., 80.)] {
            let anchor = camera.world(p, offset);
            for zoom in [0.01, 1.7, 45.] {
                camera.zoom_at(zoom, p, offset);
                assert!((camera.screen(anchor, offset) - p).magnitude() < 0.002);
                assert!((camera.world(p, offset) - anchor).magnitude() < 0.002);
            }
        }
    }
}
