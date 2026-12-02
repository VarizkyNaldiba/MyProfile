use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    AddEventListenerOptions, CustomEvent, Document, HtmlAnchorElement, HtmlElement,
    IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, PointerEvent,
    Window,
};

use super::parallax::init_parallax;

#[derive(Default)]
struct CursorState {
    mouse_x: f64,
    mouse_y: f64,
    dot_x: f64,
    dot_y: f64,
    label_x: f64,
    label_y: f64,
    is_visible: bool,
}

fn init_puture_cursor(window: &Window, document: &Document, prefers_reduced_motion: bool) {
    let cursor_dot = document
        .get_element_by_id("puture-cursor-dot")
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let cursor_label = document
        .get_element_by_id("puture-cursor-label")
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let label_text = document.get_element_by_id("cursor-label-text");

    let fine_pointer = window
        .match_media("(hover: hover) and (pointer: fine)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);

    let (Some(cursor_dot), Some(cursor_label), Some(label_text)) =
        (cursor_dot, cursor_label, label_text)
    else {
        return;
    };

    if prefers_reduced_motion || !fine_pointer {
        return;
    }

    let state = Rc::new(RefCell::new(CursorState {
        mouse_x: -100.0,
        mouse_y: -100.0,
        dot_x: -100.0,
        dot_y: -100.0,
        label_x: -100.0,
        label_y: -100.0,
        is_visible: false,
    }));

    // pointermove
    {
        let st = Rc::clone(&state);
        let dot = cursor_dot.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            let mut s = st.borrow_mut();
            s.mouse_x = e.client_x() as f64;
            s.mouse_y = e.client_y() as f64;
            if !s.is_visible {
                s.is_visible = true;
                let _ = dot.style().set_property("opacity", "1");
            }
        });
        let opts = AddEventListenerOptions::new();
        opts.set_passive(true);
        let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
            "pointermove",
            cb.as_ref().unchecked_ref(),
            &opts,
        );
        cb.forget();
    }

    // mouseleave on document
    {
        let st = Rc::clone(&state);
        let dot = cursor_dot.clone();
        let label = cursor_label.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            st.borrow_mut().is_visible = false;
            let _ = dot.style().set_property("opacity", "0");
            let _ = label.style().set_property("opacity", "0");
        });
        let _ = document.add_event_listener_with_callback("mouseleave", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Attach hover listeners on interactive elements
    if let Ok(nodes) =
        document.query_selector_all("a, button, .stack-card, .curved-card, .dossier-portrait-card")
    {
        for i in 0..nodes.length() {
            if let Some(node) = nodes.item(i) {
                if let Ok(el) = node.dyn_into::<HtmlElement>() {
                    let el_clone = el.clone();
                    let ltext = label_text.clone();
                    let clabel = cursor_label.clone();
                    let cdot = cursor_dot.clone();

                    let on_enter = Closure::<dyn FnMut()>::new(move || {
                        let label_val = if let Some(attr) = el_clone.get_attribute("data-cursor") {
                            attr
                        } else if el_clone.tag_name() == "A" {
                            let href = el_clone
                                .clone()
                                .dyn_into::<HtmlAnchorElement>()
                                .map(|a| a.href())
                                .unwrap_or_default();
                            if href.contains("#contact") {
                                "CONTACT".to_string()
                            } else if href.contains("#projects") {
                                "EXPLORE".to_string()
                            } else if href.contains("#about") {
                                "DOSSIER".to_string()
                            } else if href.contains(".pdf") {
                                "CV PDF".to_string()
                            } else if href.contains("github") {
                                "GITHUB".to_string()
                            } else if href.contains("linkedin") {
                                "LINKEDIN".to_string()
                            } else {
                                "OPEN".to_string()
                            }
                        } else if el_clone.class_list().contains("stack-card") {
                            "CAPABILITY".to_string()
                        } else if el_clone.class_list().contains("curved-card") {
                            "VIEW SYSTEM".to_string()
                        } else {
                            "SELECT".to_string()
                        };

                        ltext.set_text_content(Some(&label_val));
                        let _ = clabel.style().set_property("opacity", "1");
                        let _ = cdot.class_list().add_1("is-hovering");
                    });
                    let _ = el.add_event_listener_with_callback(
                        "mouseenter",
                        on_enter.as_ref().unchecked_ref(),
                    );
                    on_enter.forget();

                    let clabel_leave = cursor_label.clone();
                    let cdot_leave = cursor_dot.clone();
                    let on_leave = Closure::<dyn FnMut()>::new(move || {
                        let _ = clabel_leave.style().set_property("opacity", "0");
                        let _ = cdot_leave.class_list().remove_1("is-hovering");
                    });
                    let _ = el.add_event_listener_with_callback(
                        "mouseleave",
                        on_leave.as_ref().unchecked_ref(),
                    );
                    on_leave.forget();
                }
            }
        }
    }

    // 3D Tech Card Raycaster Event Integration
    {
        let ltext = label_text.clone();
        let clabel = cursor_label.clone();
        let cdot = cursor_dot.clone();
        let cb = Closure::<dyn FnMut(CustomEvent)>::new(move |e: CustomEvent| {
            let title = js_sys::Reflect::get(&e.detail(), &JsValue::from_str("title"))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_else(|| "TECH STACK".to_string());
            ltext.set_text_content(Some(&title));
            let _ = clabel.style().set_property("opacity", "1");
            let _ = cdot.class_list().add_1("is-hovering");
        });
        let _ = window.add_event_listener_with_callback("techcard-hover", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    {
        let clabel = cursor_label.clone();
        let cdot = cursor_dot.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let _ = clabel.style().set_property("opacity", "0");
            let _ = cdot.class_list().remove_1("is-hovering");
        });
        let _ = window.add_event_listener_with_callback("techcard-leave", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Cursor animation RAF loop
    type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;
    let raf_cb: RafCallback = Rc::new(RefCell::new(None));
    let raf_cb_clone = Rc::clone(&raf_cb);
    let win_raf = window.clone();
    let st_raf = Rc::clone(&state);
    let dot_raf = cursor_dot;
    let label_raf = cursor_label;

    *raf_cb.borrow_mut() = Some(Closure::new(move || {
        {
            let mut s = st_raf.borrow_mut();
            s.dot_x += (s.mouse_x - s.dot_x) * 0.35;
            s.dot_y += (s.mouse_y - s.dot_y) * 0.35;
            s.label_x += (s.mouse_x - s.label_x) * 0.16;
            s.label_y += (s.mouse_y - s.label_y) * 0.16;

            let _ = dot_raf.style().set_property(
                "transform",
                &format!("translate3d({:.2}px, {:.2}px, 0)", s.dot_x, s.dot_y),
            );
            let _ = label_raf.style().set_property(
                "transform",
                &format!(
                    "translate3d({:.2}px, {:.2}px, 0)",
                    s.label_x + 16.0,
                    s.label_y + 16.0
                ),
            );
        }

        if let Some(ref closure) = *raf_cb_clone.borrow() {
            let _ = win_raf.request_animation_frame(closure.as_ref().unchecked_ref());
        }
    }));

    if let Some(ref closure) = *raf_cb.borrow() {
        let _ = window.request_animation_frame(closure.as_ref().unchecked_ref());
    }
    // Keep closure alive for app lifetime
    std::mem::forget(raf_cb);
}

fn init_observers(document: &Document) {
    // 1. Dynamic Tone Shift Observer (Black -> Architectural White for Process)
    if let Some(methodology_section) = document.get_element_by_id("methodology") {
        if let Some(body) = document.body() {
            let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
                for entry in entries.iter() {
                    if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                        if entry.is_intersecting() {
                            let _ = body.class_list().add_1("is-light");
                        } else {
                            let _ = body.class_list().remove_1("is-light");
                        }
                    }
                }
            });
            let init = IntersectionObserverInit::new();
            init.set_threshold(&JsValue::from_f64(0.25));
            init.set_root_margin("-10% 0px -10% 0px");
            if let Ok(observer) =
                IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
            {
                observer.observe(&methodology_section);
                std::mem::forget(observer);
            }
            cb.forget();
        }
    }

    // 2. Clean Dynamic Section HUD Tracker
    if let Some(hud_name) = document.get_element_by_id("hud-chapter-name") {
        let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            for entry in entries.iter() {
                if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                    if entry.is_intersecting() {
                        let target = entry.target();
                        let ch_id = target
                            .get_attribute("data-chapter")
                            .unwrap_or_else(|| target.id());
                        let name = match ch_id.as_str() {
                            "home" | "about" => Some("ABOUT"),
                            "projects" => Some("PROJECTS"),
                            "skills" => Some("CAPABILITIES"),
                            "methodology" => Some("PROCESS"),
                            "creative" => Some("MEDIA"),
                            "contact" => Some("CONTACT"),
                            _ => None,
                        };
                        if let Some(label) = name {
                            hud_name.set_text_content(Some(label));
                        }
                    }
                }
            }
        });
        let init = IntersectionObserverInit::new();
        init.set_root_margin("-30% 0px -40% 0px");
        if let Ok(observer) =
            IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
        {
            if let Ok(nodes) = document.query_selector_all("[data-chapter], section[id]") {
                for i in 0..nodes.length() {
                    if let Some(node) = nodes.item(i) {
                        if let Ok(el) = node.dyn_into::<web_sys::Element>() {
                            observer.observe(&el);
                        }
                    }
                }
            }
            std::mem::forget(observer);
        }
        cb.forget();
    }

    // 3. Reveal on Scroll Observer
    {
        let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            for entry in entries.iter() {
                if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                    if entry.is_intersecting() {
                        let cl = entry.target().class_list();
                        let _ = cl.add_1("is-in-view");
                        let _ = cl.add_1("is-in");
                    }
                }
            }
        });
        let init = IntersectionObserverInit::new();
        init.set_threshold(&JsValue::from_f64(0.05));
        init.set_root_margin("0px 0px -20px 0px");
        if let Ok(observer) =
            IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
        {
            if let Ok(nodes) = document.query_selector_all(
                "[data-in], .reveal-on-scroll, .section-head, .glass-card, .feature-card",
            ) {
                for i in 0..nodes.length() {
                    if let Some(node) = nodes.item(i) {
                        if let Ok(el) = node.dyn_into::<web_sys::Element>() {
                            observer.observe(&el);
                        }
                    }
                }
            }
            std::mem::forget(observer);
        }
        cb.forget();
    }
}

pub fn init_runtime() {
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };

    let prefers_reduced_motion = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);

    // 1. Initialize Rust ParallaxManager
    let _parallax = init_parallax(&window, &document);

    // 2. Initialize Puture Magnetic Cursor
    init_puture_cursor(&window, &document, prefers_reduced_motion);

    // 3. Initialize IntersectionObservers (Tone shift, Chapter HUD, Reveal)
    init_observers(&document);

    // 4. Initialize Three.js Space + Lenis Smooth Scroll bridge
    if let Ok(init_fn) = js_sys::Reflect::get(&window, &JsValue::from_str("__myProfileInitSpace")) {
        if let Some(func) = init_fn.dyn_ref::<js_sys::Function>() {
            let _ = func.call0(&JsValue::NULL);
        } else {
            // Defer briefly if deferred script is still loading
            let win_clone = window.clone();
            let retry = Closure::<dyn FnMut()>::new(move || {
                if let Ok(fval) =
                    js_sys::Reflect::get(&win_clone, &JsValue::from_str("__myProfileInitSpace"))
                {
                    if let Some(f) = fval.dyn_ref::<js_sys::Function>() {
                        let _ = f.call0(&JsValue::NULL);
                    }
                }
            });
            let _ = window.add_event_listener_with_callback("load", retry.as_ref().unchecked_ref());
            retry.forget();
        }
    }
}
