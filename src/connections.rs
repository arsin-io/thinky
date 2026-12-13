use crate::model::*;
use gpui::{Hsla, PathBuilder, PathStyle, StrokeOptions, Window, point};
use lyon::{
    geom::{CubicBezierSegment, Point as CurvePoint},
    path::{LineCap, LineJoin},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Copy, Clone, Serialize, Deserialize)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Anchor {
    pub object: Uuid,
    pub edge: Edge,
    pub offset: f32,
}
#[derive(Serialize, Deserialize)]
pub struct Connection {
    pub id: Uuid,
    pub source: Anchor,
    pub target: Anchor,
}

impl Anchor {
    pub fn nearest(o: &Object, p: Pos) -> Self {
        let r = o.bounds;
        let p = p.max(&r.origin).min(&r.bottom_right());
        let (_, edge) = [
            ((p.x - r.left()).abs(), Edge::Left),
            ((p.x - r.right()).abs(), Edge::Right),
            ((p.y - r.top()).abs(), Edge::Top),
            ((p.y - r.bottom()).abs(), Edge::Bottom),
        ]
        .into_iter()
        .min_by_key(|a| a.0)
        .unwrap();
        let offset = match edge {
            Edge::Left | Edge::Right => (p.y - r.top()) / r.size.height,
            Edge::Top | Edge::Bottom => (p.x - r.left()) / r.size.width,
        };
        Self {
            object: o.id,
            edge,
            offset: offset.clamp(0., 1.),
        }
    }
    fn resolve(self, doc: &Document) -> Option<(Pos, Pos)> {
        let r = doc.object(self.object)?.bounds;
        let x = r.left() + r.size.width * self.offset;
        let y = r.top() + r.size.height * self.offset;
        Some(match self.edge {
            Edge::Left => (point(r.left(), y), pos(-1., 0.)),
            Edge::Right => (point(r.right(), y), pos(1., 0.)),
            Edge::Top => (point(x, r.top()), pos(0., -1.)),
            Edge::Bottom => (point(x, r.bottom()), pos(0., 1.)),
        })
    }
}

#[derive(Copy, Clone)]
pub struct Curve {
    start: Pos,
    a: Pos,
    b: Pos,
    end: Pos,
    normal: Pos,
}
impl Curve {
    pub fn between(
        doc: &Document,
        from: Anchor,
        to: Anchor,
        cam: Camera,
        origin: Pos,
    ) -> Option<Self> {
        let (end, n) = to.resolve(doc)?;
        Self::new(doc, from, cam.screen(end, origin), n, cam, origin)
    }
    pub fn new(
        doc: &Document,
        from: Anchor,
        end: Pos,
        normal: Pos,
        cam: Camera,
        origin: Pos,
    ) -> Option<Self> {
        let (start, n) = from.resolve(doc)?;
        let start = cam.screen(start, origin);
        let len = ((end - start).magnitude() as f32 * 0.42).clamp(1., 150. * cam.zoom);
        Some(Self {
            start,
            a: start + n * len,
            b: end + normal * len,
            end,
            normal,
        })
    }
    fn geom(self) -> CubicBezierSegment<f32> {
        let p = |v: Pos| CurvePoint::new(f32::from(v.x), f32::from(v.y));
        CubicBezierSegment {
            from: p(self.start),
            ctrl1: p(self.a),
            ctrl2: p(self.b),
            to: p(self.end),
        }
    }
    /// Position actions on the visible part, even when both endpoints are offscreen.
    pub fn visible_anchor(self, viewport: Rect) -> Option<Pos> {
        let curve = self.geom();
        let midpoint = curve.sample(0.5);
        let mut best = None;
        let mut distance = f32::INFINITY;
        curve.for_each_flattened(1., &mut |line| {
            if let Some(clipped) = line
                .clipped_x(f32::from(viewport.left())..f32::from(viewport.right()))
                .and_then(|line| {
                    line.clipped_y(f32::from(viewport.top())..f32::from(viewport.bottom()))
                })
            {
                let p = clipped.closest_point(midpoint);
                let d = (p - midpoint).square_length();
                if d < distance {
                    distance = d;
                    best = Some(pos(p.x, p.y));
                }
            }
        });
        best
    }
    pub fn hit(self, p: Pos) -> bool {
        let p = CurvePoint::new(f32::from(p.x), f32::from(p.y));
        let mut hit = false;
        self.geom().for_each_flattened(0.6, &mut |line| {
            hit |= line.square_distance_to_point(p) <= 36.;
        });
        hit
    }
    pub fn paint(self, color: Hsla, win: &mut Window) {
        let options = StrokeOptions::default()
            .with_line_width(1.25)
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);
        let mut path = PathBuilder::default().with_style(PathStyle::Stroke(options));
        path.move_to(self.start);
        path.cubic_bezier_to(self.end, self.a, self.b);
        let back = self.end + self.normal * 7.5;
        let side = point(-self.normal.y, self.normal.x) * 3.4;
        path.move_to(back + side);
        path.line_to(self.end);
        path.line_to(back - side);
        if let Ok(shape) = path.build() {
            win.paint_path(shape, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};
    #[test]
    fn attached_curves_follow_objects_and_round_trip() {
        for (dx, dy, reverse) in [
            (190., 0., false),
            (0., 190., false),
            (130., 80., false),
            (44., 3., false),
            (160., -25., true),
        ] {
            let mut doc = Document::default();
            let r = Rect::new(pos(0., 0.), size(px(40.), px(32.)));
            let a = doc.insert(r, Content::Rectangle);
            let b = doc.insert(Rect::new(pos(dx, dy), r.size), Content::Rectangle);
            let (a, b) = if reverse { (b, a) } else { (a, b) };
            let src = doc.object(a).unwrap();
            let dst = doc.object(b).unwrap();
            let from = Anchor::nearest(src, dst.bounds.center());
            let to = Anchor::nearest(dst, src.bounds.center());
            doc.connections.push(Connection {
                id: Uuid::new_v4(),
                source: from,
                target: to,
            });
            let mut doc: Document =
                serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
            let cam = Camera::default();
            let origin = pos(7., 39.);
            let curve = Curve::between(&doc, from, to, cam, origin).unwrap();
            let mid = curve.geom().sample(0.5);
            assert!(curve.hit(pos(mid.x, mid.y)));
            let delta = pos(-36., 87.);
            doc.objects
                .iter_mut()
                .find(|o| o.id == b)
                .unwrap()
                .bounds
                .origin += delta;
            let moved = Curve::between(&doc, from, to, cam, origin).unwrap();
            assert_eq!(moved.end, curve.end + delta);
            assert_eq!(moved.start, curve.start);
            doc.remove(b);
            assert!(doc.connections.is_empty());
        }
    }
}
