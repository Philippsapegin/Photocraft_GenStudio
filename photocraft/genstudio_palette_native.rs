//! Native ownership and physical placement of Studio. No new unsafe code.
#[derive(Default)]
pub struct Hooks {
    #[cfg(target_os = "windows")]
    root: std::sync::atomic::AtomicIsize,
    #[cfg(target_os = "windows")]
    palettes: [Palette; 3],
}

#[cfg(target_os = "windows")]
#[derive(Default)]
struct Palette {
    handle: std::sync::atomic::AtomicIsize,
    #[cfg(target_os = "windows")]
    shape: std::sync::Mutex<Option<(i32, i32, i32)>>,
}
#[cfg(not(target_os = "windows"))]
impl eframe::ViewportHooks for Hooks {}

#[cfg(target_os = "windows")]
mod platform {
    use super::{Hooks, Palette};
    use photocraft_ui_egui::{genstudio_lora_ui as loras, genstudio_palette as studio};
    fn slot(viewport: egui::ViewportId) -> Option<usize> {
        [studio::id(), loras::browser_viewport(), loras::settings_viewport()]
            .iter().position(|id| *id == viewport)
    }
    use eframe::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
    use std::sync::atomic::Ordering;
    use winit::{
        dpi::PhysicalPosition,
        platform::windows::WindowAttributesExtWindows,
        window::{Window, WindowAttributes},
    };
    fn raw(window: &Window) -> Option<isize> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
            _ => None,
        }
    }
    fn owner_rect(target: isize) -> Option<winsafe::RECT> {
        let mut rect = None;
        let _ = winsafe::EnumWindows(|window| {
            if window.ptr() as isize == target {
                rect = window.GetWindowRect().ok();
                false
            } else {
                true
            }
        });
        rect
    }
    fn rounded_region(width: i32, height: i32, radius: i32) -> winsafe::SysResult<winsafe::guard::DeleteObjectGuard<winsafe::HRGN>> {
        use winsafe::{HRGN, RECT, co::RGN};
        // winsafe 0.0.29's CreateRoundRectRgn passes the top edge as its bottom.
        // Compose matching top and bottom scanlines with the full-width center.
        let region = HRGN::CreateRectRgn(RECT { left: 0, top: radius, right: width, bottom: height - radius })?;
        for y in 0..radius {
            let r = f64::from(radius);
            let dy = r - f64::from(y) - 0.5;
            let inset = (r - (r * r - dy * dy).sqrt()).round() as i32;
            for top in [y, height - 1 - y] {
                let row = HRGN::CreateRectRgn(RECT { left: inset, top, right: width - inset, bottom: top + 1 })?;
                region.CombineRgn(&region, &row, RGN::OR)?;
            }
        }
        Ok(region)
    }

    fn update_shape(palette: &Palette, handle: isize, index: usize, ctx: Option<&egui::Context>) {
        use winsafe::{HwndPlace, POINT, SIZE, co};
        let _ = winsafe::EnumWindows(|hwnd| {
            if hwnd.ptr() as isize != handle { return true; }
            let Ok(rect) = hwnd.GetWindowRect() else { return false };
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            if width < 2 || height < 2 || hwnd.IsIconic() { return false; }
            let dpi = hwnd.GetDpiForWindow().max(96) as f32 / 96.0;
            let scale = dpi * ctx.map_or(1.0, egui::Context::zoom_factor);
            let radius = ctx.map_or(12.0, |c| f32::from(c.global_style().visuals.window_corner_radius.nw));
            let radius = ((radius * scale).round() as i32).min(width / 2).min(height / 2);
            let new_shape = Some((width, height, radius));
            let Ok(mut previous) = palette.shape.lock() else { return false };
            if index != 0
                && let Ok(info) = hwnd.MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST).GetMonitorInfo()
            {
                let work = info.rcWork;
                if index == 1 && let Some(ctx) = ctx {
                    loras::set_work_height(ctx, (work.bottom - work.top) as f32 / scale);
                }
                // Growing a folder near a screen edge must leave the last row reachable.
                if new_shape != *previous {
                    let x = rect.left.min(work.right - width).max(work.left);
                    let y = rect.top.min(work.bottom - height).max(work.top);
                    if x != rect.left || y != rect.top {
                        let _ = hwnd.SetWindowPos(HwndPlace::None, POINT { x, y }, SIZE::new(),
                            co::SWP::NOSIZE | co::SWP::NOZORDER | co::SWP::NOACTIVATE);
                    }
                }
            }
            if new_shape == *previous { return false; }
            if let Ok(mut region) = rounded_region(width, height, radius)
                && hwnd.SetWindowRgn(&region, true).is_ok()
            {
                // Windows owns the region following successful installation.
                let _ = region.leak();
                *previous = new_shape;
            }
            false
        });
    }
    impl eframe::ViewportHooks for Hooks {
        fn window_attributes(
            &self,
            ctx: &egui::Context,
            viewport: egui::ViewportId,
            attributes: &mut WindowAttributes,
        ) {
            let Some(index) = slot(viewport) else { return };
            // winit's undecorated shadow shifts WM_NCCALCSIZE by one pixel.
            *attributes = attributes.clone().with_undecorated_shadow(false);
            if index != 0 {
                let owner = self.palettes[0].handle.load(Ordering::Relaxed);
                if owner != 0 {
                    *attributes = attributes.clone().with_owner_window(owner as _);
                    if let Some(rect) = owner_rect(owner) {
                        *attributes = attributes.clone().with_position(PhysicalPosition::new(rect.left + 24, rect.top + 64));
                    }
                }
                return;
            }
            let root = self.root.load(Ordering::Relaxed);
            if root != 0 {
                *attributes = attributes.clone().with_owner_window(root as _);
            }
            if let Some(p) = photocraft_ui_egui::genstudio_palette::requested_position(ctx) {
                *attributes = attributes
                    .clone()
                    .with_position(PhysicalPosition::new(p.x as i32, p.y as i32));
            } else if let Some(rect) = owner_rect(root) {
                let width = (940.0 * ctx.pixels_per_point()).round() as i32;
                let height = (650.0 * ctx.pixels_per_point()).round() as i32;
                *attributes = attributes.clone().with_position(PhysicalPosition::new(
                    rect.left + (rect.right - rect.left - width) / 2,
                    rect.top + (rect.bottom - rect.top - height) / 2,
                ));
            }
        }
        fn window_created(&self, viewport: egui::ViewportId, window: &Window) {
            let Some(handle) = raw(window) else { return };
            if viewport == egui::ViewportId::ROOT {
                self.root.store(handle, Ordering::Relaxed);
            }
            let Some(index) = slot(viewport) else { return };
            let palette = &self.palettes[index];
            palette.handle.store(handle, Ordering::Relaxed);
            if let Ok(mut shape) = palette.shape.lock() { *shape = None; }
            crate::window_frame::palette_frame(handle);
            update_shape(palette, handle, index, None);
            if index != 0 { return }
            // Keep the title reachable when a saved monitor has been disconnected.
            if let Ok(at) = window.outer_position() {
                let monitors: Vec<_> = window.available_monitors().collect();
                let visible = monitors.iter().any(|m| {
                    let p = m.position();
                    let s = m.size();
                    at.x >= p.x
                        && at.y >= p.y
                        && i64::from(at.x) + 64 <= i64::from(p.x) + i64::from(s.width)
                        && i64::from(at.y) + 24 <= i64::from(p.y) + i64::from(s.height)
                });
                if !visible
                    && let Some(monitor) = window
                        .current_monitor()
                        .or_else(|| monitors.first().cloned())
                {
                    let p = monitor.position();
                    let s = monitor.size();
                    let size = window.outer_size();
                    window.set_outer_position(PhysicalPosition::new(
                        p.x + (s.width.saturating_sub(size.width) / 2) as i32,
                        p.y + (s.height.saturating_sub(size.height) / 2) as i32,
                    ));
                }
            }
        }
        fn window_destroyed(&self, viewport: egui::ViewportId) {
            if let Some(index) = slot(viewport) {
                self.palettes[index].handle.store(0, Ordering::Relaxed);
            }
        }
        fn raw_input(&self, ctx: &egui::Context, input: &mut egui::RawInput) {
            let Some(index) = slot(input.viewport_id) else { return };
            let palette = &self.palettes[index];
            let handle = palette.handle.load(Ordering::Relaxed);
            if handle != 0 {
                crate::window_frame::palette_frame(handle);
                update_shape(palette, handle, index, Some(ctx));
            }
            if index == 0 { studio::raw_input(ctx, input); }
        }
    }
}
