use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, PointerEvent, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParallaxType {
    Scroll,
    Inner,
    Stagger,
    Mouse,
}

#[derive(Clone)]
pub struct ParallaxItem {
    pub el: HtmlElement,
    pub kind: ParallaxType,
    pub speed: f64,
    pub dir: f64,
    pub mouse_factor: f64,
    pub scroll_y_offset: f64,
    pub mouse_x_offset: f64,
    pub mouse_y_offset: f64,
    pub scale: f64,
}

pub struct ParallaxManager {
    items: Vec<ParallaxItem>,
    is_reduced_motion: bool,
    is_fine_pointer: bool,
    is_mobile: bool,
    mouse_x: f64,
    mouse_y: f64,
    cur_mouse_x: f64,
    cur_mouse_y: f64,
    has_mouse_moved: bool,
}

pub fn compute_parallax_offset(kind: ParallaxType, progress: f64, speed: f64, dir: f64, damping: f64) -> f64 {
    match kind {
        ParallaxType::Scroll => progress * speed * 60.0 * damping,
        ParallaxType::Inner => progress.clamp(-1.0, 1.0) * speed * 42.0 * damping,
        ParallaxType::Stagger => progress * dir * speed * damping,
        ParallaxType::Mouse => 0.0,
    }
}

impl ParallaxManager {
    pub fn new(window: &Window) -> Self {
        let is_reduced_motion = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        let is_fine_pointer = window
            .match_media("(hover: hover) and (pointer: fine)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        let width = window
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0);

        Self {
            items: Vec::new(),
            is_reduced_motion,
            is_fine_pointer,
            is_mobile: width < 768.0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            cur_mouse_x: 0.0,
            cur_mouse_y: 0.0,
            has_mouse_moved: false,
        }
    }

    pub fn is_reduced_motion(&self) -> bool {
        self.is_reduced_motion
    }

    pub fn collect_elements(&mut self, document: &Document) {
        self.items.clear();

        if let Ok(nodes) = document.query_selector_all("[data-parallax-speed]") {
            for i in 0..nodes.length() {
                if let Some(node) = nodes.item(i) {
                    if let Ok(el) = node.dyn_into::<HtmlElement>() {
                        if el.get_attribute("data-parallax-type").as_deref() == Some("stagger") {
                            continue;
                        }
                        let speed = el
                            .get_attribute("data-parallax-speed")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0);
                        let mouse_factor = el
                            .get_attribute("data-parallax-mouse")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0);
                        let dir = el
                            .get_attribute("data-parallax-dir")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(1.0);
                        self.items.push(ParallaxItem {
                            el,
                            kind: ParallaxType::Scroll,
                            speed,
                            dir,
                            mouse_factor,
                            scroll_y_offset: 0.0,
                            mouse_x_offset: 0.0,
                            mouse_y_offset: 0.0,
                            scale: 1.0,
                        });
                    }
                }
            }
        }

        if let Ok(nodes) = document.query_selector_all("[data-parallax-inner]") {
            for i in 0..nodes.length() {
                if let Some(node) = nodes.item(i) {
                    if let Ok(el) = node.dyn_into::<HtmlElement>() {
                        let speed = el
                            .get_attribute("data-parallax-inner")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.2);
                        self.items.push(ParallaxItem {
                            el,
                            kind: ParallaxType::Inner,
                            speed,
                            dir: 1.0,
                            mouse_factor: 0.0,
                            scroll_y_offset: 0.0,
                            mouse_x_offset: 0.0,
                            mouse_y_offset: 0.0,
                            scale: 1.12,
                        });
                    }
                }
            }
        }

        if let Ok(nodes) = document.query_selector_all("[data-parallax-type=\"stagger\"]") {
            for i in 0..nodes.length() {
                if let Some(node) = nodes.item(i) {
                    if let Ok(el) = node.dyn_into::<HtmlElement>() {
                        let speed = el
                            .get_attribute("data-parallax-speed")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(24.0);
                        let dir = el
                            .get_attribute("data-parallax-dir")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(1.0);
                        self.items.push(ParallaxItem {
                            el,
                            kind: ParallaxType::Stagger,
                            speed,
                            dir,
                            mouse_factor: 0.0,
                            scroll_y_offset: 0.0,
                            mouse_x_offset: 0.0,
                            mouse_y_offset: 0.0,
                            scale: 1.0,
                        });
                    }
                }
            }
        }

        if let Ok(nodes) = document.query_selector_all("[data-parallax-mouse]:not([data-parallax-speed])") {
            for i in 0..nodes.length() {
                if let Some(node) = nodes.item(i) {
                    if let Ok(el) = node.dyn_into::<HtmlElement>() {
                        let mouse_factor = el
                            .get_attribute("data-parallax-mouse")
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.04);
                        self.items.push(ParallaxItem {
                            el,
                            kind: ParallaxType::Mouse,
                            speed: 0.0,
                            dir: 1.0,
                            mouse_factor,
                            scroll_y_offset: 0.0,
                            mouse_x_offset: 0.0,
                            mouse_y_offset: 0.0,
                            scale: 1.0,
                        });
                    }
                }
            }
        }
    }

    pub fn update_on_scroll(&mut self, window_height: f64) {
        if self.is_reduced_motion {
            return;
        }
        let damping = if self.is_mobile { 0.45 } else { 1.0 };
        let view_center = window_height / 2.0;

        for item in &mut self.items {
            let rect = item.el.get_bounding_client_rect();
            if rect.bottom() < -120.0 || rect.top() > window_height + 120.0 {
                continue;
            }
            let element_center = rect.top() + rect.height() / 2.0;
            let progress = (element_center - view_center) / window_height;
            if item.kind != ParallaxType::Mouse {
                item.scroll_y_offset =
                    compute_parallax_offset(item.kind, progress, item.speed, item.dir, damping);
            }
            Self::apply_transform(item);
        }
    }

    pub fn update_on_frame(&mut self) {
        if self.is_reduced_motion || !self.is_fine_pointer || !self.has_mouse_moved {
            return;
        }
        self.cur_mouse_x += (self.mouse_x - self.cur_mouse_x) * 0.075;
        self.cur_mouse_y += (self.mouse_y - self.cur_mouse_y) * 0.075;

        for item in &mut self.items {
            if item.mouse_factor > 0.0 {
                item.mouse_x_offset = self.cur_mouse_x * item.mouse_factor * 18.0;
                item.mouse_y_offset = self.cur_mouse_y * item.mouse_factor * 18.0;
                Self::apply_transform(item);
            }
        }
    }

    pub fn set_mouse(&mut self, norm_x: f64, norm_y: f64) {
        self.has_mouse_moved = true;
        self.mouse_x = norm_x;
        self.mouse_y = norm_y;
    }

    pub fn set_mobile(&mut self, is_mobile: bool) {
        self.is_mobile = is_mobile;
    }

    pub fn reset_all(&mut self) {
        for item in &self.items {
            let _ = item.el.style().set_property("transform", "");
        }
        self.items.clear();
    }

    fn apply_transform(item: &ParallaxItem) {
        let total_x = item.mouse_x_offset;
        let total_y = item.scroll_y_offset + item.mouse_y_offset;
        let transform = if (item.scale - 1.0).abs() > f64::EPSILON {
            format!("translate3d({total_x:.2}px, {total_y:.2}px, 0) scale({})", item.scale)
        } else {
            format!("translate3d({total_x:.2}px, {total_y:.2}px, 0)")
        };
        let _ = item.el.style().set_property("transform", &transform);
    }
}

pub fn init_parallax(window: &Window, document: &Document) -> Rc<RefCell<ParallaxManager>> {
    let mut manager = ParallaxManager::new(window);
    if manager.is_reduced_motion() {
        manager.reset_all();
    } else {
        manager.collect_elements(document);
        let wh = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(900.0);
        manager.update_on_scroll(wh);
    }
    let shared = Rc::new(RefCell::new(manager));

    if !shared.borrow().is_reduced_motion() {
        // Resize listener
        {
            let shared_resize = Rc::clone(&shared);
            let win_resize = window.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let w = win_resize.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
                let h = win_resize.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(900.0);
                let mut mgr = shared_resize.borrow_mut();
                mgr.set_mobile(w < 768.0);
                mgr.update_on_scroll(h);
            });
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(true);
            let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
                "resize",
                cb.as_ref().unchecked_ref(),
                &opts,
            );
            cb.forget();
        }

        // Pointermove listener for mouse-reactive parallax
        if shared.borrow().is_fine_pointer {
            let shared_mouse = Rc::clone(&shared);
            let win_mouse = window.clone();
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                let w = win_mouse.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0).max(1.0);
                let h = win_mouse.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(900.0).max(1.0);
                let nx = (e.client_x() as f64 / w) * 2.0 - 1.0;
                let ny = (e.client_y() as f64 / h) * 2.0 - 1.0;
                shared_mouse.borrow_mut().set_mouse(nx, ny);
            });
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(true);
            let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
                "pointermove",
                cb.as_ref().unchecked_ref(),
                &opts,
            );
            cb.forget();
        }

        // Expose callbacks for Lenis bridge
        {
            let shared_scroll = Rc::clone(&shared);
            let win_scroll = window.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let h = win_scroll.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(900.0);
                shared_scroll.borrow_mut().update_on_scroll(h);
            });
            let _ = js_sys::Reflect::set(
                window,
                &JsValue::from_str("__myProfileParallaxScroll"),
                cb.as_ref(),
            );
            cb.forget();
        }

        {
            let shared_frame = Rc::clone(&shared);
            let cb = Closure::<dyn FnMut()>::new(move || {
                shared_frame.borrow_mut().update_on_frame();
            });
            let _ = js_sys::Reflect::set(
                window,
                &JsValue::from_str("__myProfileParallaxFrame"),
                cb.as_ref(),
            );
            cb.forget();
        }
    }

    shared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallax_offset_calculations_match_ts_engine() {
        assert!((compute_parallax_offset(ParallaxType::Scroll, 0.5, 0.2, 1.0, 1.0) - 6.0).abs() < 1e-6);
        // Inner clamps progress to [-1, 1]
        assert!((compute_parallax_offset(ParallaxType::Inner, 2.0, 0.2, 1.0, 1.0) - 8.4).abs() < 1e-6);
        assert!((compute_parallax_offset(ParallaxType::Inner, -2.0, 0.2, 1.0, 0.5) + 4.2).abs() < 1e-6);
        assert!((compute_parallax_offset(ParallaxType::Stagger, 0.5, 28.0, -1.0, 1.0) + 14.0).abs() < 1e-6);
    }
}
