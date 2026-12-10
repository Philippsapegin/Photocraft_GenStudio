//! Small GenGate controls that follow the editor's active theme.
pub fn checkbox(ui: &mut egui::Ui, value: &mut bool, label: &str) -> egui::Response {
    ui.checkbox(value, label)
}
pub fn modal_allows(app:&crate::PhotocraftApp, id:&str)->bool {
    crate::menus::allows(app,&crate::shortcut_dispatch::keymap_command(id))
}
pub fn paint_icon(ui:&mut egui::Ui, rect:egui::Rect, name:&str, _size:f32, _color:egui::Color32) {
    use craft::ui::contract::Show;
    use craft::ui::display::Icon;
    use craft::ui::primitives::IconSpec;
    let spec=IconSpec::svg(craft::behavior::IconId::from(std::borrow::Cow::Owned(name.to_owned())));
    let mut child=ui.new_child(egui::UiBuilder::new().max_rect(rect));
    Icon::new(spec).show(&mut child);
}
pub fn cap_text_events(events: &mut [egui::Event]) {
    for event in events {
        if let egui::Event::Text(text) | egui::Event::Paste(text) = event {
            let limit = 1 << 20;
            if text.len() > limit {
                let mut end = limit;
                while !text.is_char_boundary(end) { end -= 1; }
                text.truncate(end);
            }
        }
    }
}

pub fn resize_zones(ui:&mut egui::Ui) {
    use egui::{CursorIcon as C, ResizeDirection as D};
    let r=ui.ctx().content_rect();
    let edge=5.0;
    for (name, area, direction, cursor) in [
        ("nw",egui::Rect::from_min_size(r.min,egui::vec2(edge,edge)),D::NorthWest,C::ResizeNwSe),
        ("ne",egui::Rect::from_min_size(r.right_top()-egui::vec2(edge,0.0),egui::vec2(edge,edge)),D::NorthEast,C::ResizeNeSw),
        ("sw",egui::Rect::from_min_size(r.left_bottom()-egui::vec2(0.0,edge),egui::vec2(edge,edge)),D::SouthWest,C::ResizeNeSw),
        ("se",egui::Rect::from_min_size(r.max-egui::vec2(edge,edge),egui::vec2(edge,edge)),D::SouthEast,C::ResizeNwSe),
        ("n",egui::Rect::from_min_max(r.min+egui::vec2(edge,0.0),r.right_top()+egui::vec2(-edge,edge)),D::North,C::ResizeVertical),
        ("s",egui::Rect::from_min_max(r.left_bottom()+egui::vec2(edge,-edge),r.max-egui::vec2(edge,0.0)),D::South,C::ResizeVertical),
        ("w",egui::Rect::from_min_max(r.min+egui::vec2(0.0,edge),r.left_bottom()+egui::vec2(edge,-edge)),D::West,C::ResizeHorizontal),
        ("e",egui::Rect::from_min_max(r.right_top()+egui::vec2(-edge,edge),r.max-egui::vec2(0.0,edge)),D::East,C::ResizeHorizontal),
    ] {
        let response=ui.interact(area,egui::Id::unique(("gengate-palette-resize",name)),egui::Sense::drag()).on_hover_cursor(cursor);
        if response.drag_started() {ui.ctx().send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));}
    }
}

#[cfg(test)]
pub struct MenuItem {pub id:String,pub path:Vec<String>}
#[cfg(test)]
pub fn menu_items(app:&crate::PhotocraftApp)->Vec<MenuItem> {
    crate::menus::menu_rows(app).into_iter().map(|row|MenuItem {id:row.command.id.to_string(),path:row.path}).collect()
}
