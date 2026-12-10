//! Adapter for GenGate overlays, using the editor's canvas mapping.
use craft::behavior::CanvasView;
use craft::behavior::kurbo::Point;

pub struct ViewXform {
    pub rect: egui::Rect,
    pub zoom: f32,
    pub center: [f32; 2],
    pub flip: bool,
    pub rotation: f32,
    pub aspect: f32,
}
impl ViewXform {
    pub fn from_canvas(rect: egui::Rect, view: &CanvasView) -> Self {
        Self { rect, zoom: view.zoom as f32, center: [view.center.x as f32, view.center.y as f32],
            flip: view.flip_x, rotation: view.rotation as f32, aspect: view.aspect as f32 }
    }
    pub fn to_screen(&self, x: f32, y: f32) -> egui::Pos2 {
        CanvasView::new(self.rect, Point::new(f64::from(self.center[0]), f64::from(self.center[1])), f64::from(self.zoom))
            .rotation(f64::from(self.rotation)).flip_x(self.flip).aspect(f64::from(self.aspect))
            .to_screen(Point::new(f64::from(x), f64::from(y)))
    }
    pub fn doc_rect(&self, r: photocraft_geom::Rect) -> egui::Rect {
        let points = [(r.x0,r.y0),(r.x1,r.y0),(r.x1,r.y1),(r.x0,r.y1)].map(|(x,y)| self.to_screen(x as f32,y as f32));
        points.into_iter().fold(egui::Rect::NOTHING, |bounds, p| bounds.union(egui::Rect::from_min_max(p,p)))
    }
}
