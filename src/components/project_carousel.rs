use std::collections::HashMap;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{KeyboardEvent, PointerEvent, WheelEvent};

use crate::data::projects::{
    filter_projects, get_honor_badge_class, get_project_honor, get_short_project_title,
    Project, ProjectLink, CATEGORIES,
};

use super::icons::{IconKind, SvgIcon};

const STORAGE_KEY: &str = "vnr_card_cover_indexes";

fn load_cover_indexes() -> HashMap<u32, usize> {
    let Some(window) = web_sys::window() else {
        return HashMap::new();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return HashMap::new();
    };
    let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
        return HashMap::new();
    };
    serde_json::from_str::<HashMap<String, usize>>(&raw)
        .map(|m| {
            m.into_iter()
                .filter_map(|(k, v)| k.parse::<u32>().ok().map(|id| (id, v)))
                .collect()
        })
        .unwrap_or_default()
}

fn save_cover_indexes(map: &HashMap<u32, usize>) {
    let Some(window) = web_sys::window() else { return };
    let Ok(Some(storage)) = window.local_storage() else { return };
    let str_map: HashMap<String, usize> = map.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    if let Ok(json) = serde_json::to_string(&str_map) {
        let _ = storage.set_item(STORAGE_KEY, &json);
    }
}

fn link_icon_kind(link: &ProjectLink) -> IconKind {
    let url = link.url.to_lowercase();
    let ltype = link.link_type.to_lowercase();
    let label = link.label.to_lowercase();

    if url.contains("github.com") || ltype == "repo" {
        IconKind::Github
    } else if url.contains("colab.research.google.com") || label.contains("colab") || ltype == "colab" {
        IconKind::GoogleColab
    } else if url.contains("huggingface.co") || label.contains("huggingface") || ltype == "huggingface" {
        IconKind::HuggingFace
    } else if url.contains("kaggle.com") || label.contains("kaggle") || ltype == "kaggle" {
        IconKind::Kaggle
    } else if ltype == "doc"
        || url.ends_with(".pdf")
        || label.contains("sk")
        || label.contains("award")
        || label.contains("letter")
    {
        IconKind::FileText
    } else {
        IconKind::ExternalLink
    }
}

#[component]
pub fn TomDeKoningCarousel() -> impl IntoView {
    let selected_cat = RwSignal::new("All".to_string());
    let current_index = RwSignal::new(0usize);
    let selected_project = RwSignal::new(None::<&'static Project>);
    let active_modal_img = RwSignal::new(0usize);
    let card_cover_indexes = RwSignal::new(load_cover_indexes());

    let toast_message = RwSignal::new(None::<String>);
    let toast_seq = RwSignal::new(0u64);

    let is_auto_play = RwSignal::new(true);
    let is_hovered = RwSignal::new(false);
    let elapsed_secs = RwSignal::new(0u8);

    let drag_start_x = RwSignal::new(0.0f64);
    let is_pointer_down = RwSignal::new(false);
    let last_wheel_time = RwSignal::new(0.0f64);

    let filtered_projects = Memo::new(move |_| filter_projects(&selected_cat.get()));

    let handle_prev = move || {
        let total = filtered_projects.get_untracked().len();
        if total <= 1 {
            current_index.set(0);
        } else {
            current_index.update(|idx| *idx = (*idx + total - 1) % total);
        }
        elapsed_secs.set(0);
    };

    let handle_next = move || {
        let total = filtered_projects.get_untracked().len();
        if total <= 1 {
            current_index.set(0);
        } else {
            current_index.update(|idx| *idx = (*idx + 1) % total);
        }
        elapsed_secs.set(0);
    };

    let show_toast = move |msg: String| {
        let next_seq = toast_seq.get_untracked() + 1;
        toast_seq.set(next_seq);
        toast_message.set(Some(msg));

        if let Some(window) = web_sys::window() {
            let cb = Closure::once(move || {
                if toast_seq.get_untracked() == next_seq {
                    toast_message.set(None);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                2800,
            );
            cb.forget();
        }
    };

    let update_card_cover = move |proj_id: u32, new_idx: usize, proj_title: &'static str| {
        card_cover_indexes.update(|map| {
            map.insert(proj_id, new_idx);
            save_cover_indexes(map);
        });
        show_toast(format!("Cover photo for \"{proj_title}\" saved!"));
    };

    // Mount-only side effects: 6s Autoplay ticker + Keyboard navigation
    Effect::new(move |_| {
        let Some(window) = web_sys::window() else { return };

        // 1s ticker managing the 6s reading pause
        let tick_cb = Closure::<dyn FnMut()>::new(move || {
            if !is_auto_play.get_untracked()
                || is_hovered.get_untracked()
                || selected_project.get_untracked().is_some()
            {
                return;
            }
            let next = elapsed_secs.get_untracked() + 1;
            if next >= 6 {
                elapsed_secs.set(0);
                let total = filtered_projects.get_untracked().len();
                if total > 1 {
                    current_index.update(|idx| *idx = (*idx + 1) % total);
                }
            } else {
                elapsed_secs.set(next);
            }
        });
        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            tick_cb.as_ref().unchecked_ref(),
            1000,
        );
        tick_cb.forget();

        // Keyboard navigation (ArrowLeft, ArrowRight, Escape)
        let key_cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            if selected_project.get_untracked().is_some() {
                if e.key() == "Escape" {
                    selected_project.set(None);
                }
                return;
            }
            match e.key().as_str() {
                "ArrowLeft" => {
                    let total = filtered_projects.get_untracked().len();
                    if total > 1 {
                        current_index.update(|idx| *idx = (*idx + total - 1) % total);
                    }
                    elapsed_secs.set(0);
                }
                "ArrowRight" => {
                    let total = filtered_projects.get_untracked().len();
                    if total > 1 {
                        current_index.update(|idx| *idx = (*idx + 1) % total);
                    }
                    elapsed_secs.set(0);
                }
                _ => {}
            }
        });
        let _ = window.add_event_listener_with_callback("keydown", key_cb.as_ref().unchecked_ref());
        key_cb.forget();
    });

    let on_pointer_down = move |e: PointerEvent| {
        drag_start_x.set(e.client_x() as f64);
        is_pointer_down.set(true);
    };

    let on_pointer_up = move |e: PointerEvent| {
        if !is_pointer_down.get_untracked() {
            return;
        }
        is_pointer_down.set(false);
        let delta_x = (e.client_x() as f64) - drag_start_x.get_untracked();
        if delta_x < -45.0 {
            handle_next();
        } else if delta_x > 45.0 {
            handle_prev();
        }
    };

    let on_3d_wheel = move |e: WheelEvent| {
        let now = js_sys::Date::now();
        if now - last_wheel_time.get_untracked() < 260.0 {
            return;
        }
        let dx = e.delta_x();
        let dy = e.delta_y();
        let delta = if dx.abs() >= dy.abs() { dx } else { dy };
        if delta > 20.0 {
            handle_next();
            last_wheel_time.set(now);
        } else if delta < -20.0 {
            handle_prev();
            last_wheel_time.set(now);
        }
    };

    view! {
        <section
            class="section-padding carousel-section"
            id="projects"
            aria-labelledby="projects-title"
            data-chapter="projects"
            data-in=""
        >
            <div class="container">
                <div class="section-head">
                    <div class="kicker">"Featured Projects"</div>
                    <h2 class="section-title" id="projects-title">"Featured Projects & Portfolios"</h2>
                    <p class="section-subtitle">
                        "Explore applied machine learning architectures, edge IoT telemetry, WebGIS, and enterprise platforms. Use navigation buttons or hold Shift + mouse wheel to traverse."
                    </p>
                </div>

                <div class="carousel-controls-bar">
                    <div class="carousel-filter-pills" role="group" aria-label="Project category filter">
                        {CATEGORIES.iter().map(|cat| {
                            let cat_id = cat.id;
                            let is_active = move || selected_cat.get() == cat_id;
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || if is_active() { "true" } else { "false" }
                                    class=move || if is_active() { "filter-pill active" } else { "filter-pill" }
                                    on:click=move |_| {
                                        selected_cat.set(cat_id.to_string());
                                        current_index.set(0);
                                        elapsed_secs.set(0);
                                    }
                                >
                                    {cat.label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>

            <div
                class="carousel-3d-stage-wrapper"
                on:mouseenter=move |_| is_hovered.set(true)
                on:mouseleave=move |e| {
                    is_hovered.set(false);
                    if is_pointer_down.get_untracked() {
                        is_pointer_down.set(false);
                        let delta_x = (e.client_x() as f64) - drag_start_x.get_untracked();
                        if delta_x < -45.0 {
                            handle_next();
                        } else if delta_x > 45.0 {
                            handle_prev();
                        }
                    }
                }
                on:wheel=on_3d_wheel
                on:pointerdown=on_pointer_down
                on:pointerup=on_pointer_up
            >
                <div class="carousel-3d-bg-canvas" aria-hidden="true">
                    <div class="carousel-3d-pedestal-platform">
                        <div class="pedestal-ring-glow"></div>
                    </div>
                </div>

                {move || {
                    let list = filtered_projects.get();
                    let idx = current_index.get();
                    let active = list.get(idx).or_else(|| list.first()).copied();
                    active.map(|proj| {
                        let short_title = get_short_project_title(proj);
                        let primary_cat = proj.categories.first().copied().unwrap_or("");
                        view! {
                            <div class="carousel-3d-hero-meta" aria-hidden="true">
                                <div class="carousel-3d-watermark-title animate-in-out-title">
                                    {short_title}
                                </div>
                                <div class="carousel-3d-watermark-subtitle animate-in-out-subtitle">
                                    {primary_cat} <span class="meta-sep">"/"</span> {proj.role}
                                </div>
                            </div>
                        }
                    })
                }}

                <div class="carousel-3d-viewport">
                    {move || {
                        let list = filtered_projects.get();
                        let total = list.len() as isize;
                        let cur = current_index.get() as isize;
                        let covers = card_cover_indexes.get();

                        list.into_iter().enumerate().filter_map(|(idx, proj)| {
                            let mut diff = (idx as isize) - cur;
                            if total > 0 {
                                while diff > total / 2 {
                                    diff -= total;
                                }
                                while diff < -total / 2 {
                                    diff += total;
                                }
                            }
                            if diff.abs() > 2 {
                                return None;
                            }

                            let total_imgs = proj.images.len();
                            let active_cover_idx = covers.get(&proj.id).copied().unwrap_or(0);
                            let cover_img = proj
                                .images
                                .get(active_cover_idx)
                                .or_else(|| proj.images.first())
                                .copied()
                                .unwrap_or("");
                            let honor = get_project_honor(proj.slug);
                            let is_center = diff == 0;
                            let short_title = get_short_project_title(proj);

                            let angle = (diff as f64) * 25.0;
                            let rotate_y = -angle;
                            let translate_x = (diff as f64) * 325.0;
                            let translate_z = -(diff.abs() as f64) * 135.0;
                            let scale = if is_center {
                                1.0
                            } else {
                                (1.0 - (diff.abs() as f64) * 0.12).max(0.78)
                            };
                            let opacity = if is_center {
                                1.0
                            } else if diff.abs() == 1 {
                                0.72
                            } else {
                                0.35
                            };
                            let z_index = 20 - diff.abs();

                            let frame_style = format!(
                                "transform: translate3d({translate_x}px, 0px, {translate_z}px) rotateY({rotate_y}deg) scale({scale}); opacity: {opacity}; z-index: {z_index};"
                            );
                            let frame_class = if is_center {
                                "carousel-3d-card-frame is-center"
                            } else {
                                "carousel-3d-card-frame is-side"
                            };

                            let primary_cat = proj.categories.first().copied().unwrap_or("ENGINEERED SYSTEM");
                            let proj_icon = IconKind::from(proj.icon);
                            let prev_label = format!("Previous photo for {short_title}");
                            let next_label = format!("Next photo for {short_title}");
                            let explore_label = format!("Explore technical specifications for {short_title}");

                            Some(view! {
                                <div
                                    class=frame_class
                                    style=frame_style
                                    on:click=move |_| {
                                        if !is_center {
                                            current_index.set(idx);
                                            elapsed_secs.set(0);
                                        } else {
                                            selected_project.set(Some(proj));
                                            active_modal_img.set(active_cover_idx);
                                        }
                                    }
                                >
                                    <article class="carousel-project-card curved-card">
                                        <div class="curved-card-header">
                                            <div class="card-index-row">
                                                <div class="card-index-left" style="display: inline-flex; align-items: center; gap: 0.4rem;">
                                                    <SvgIcon
                                                        kind=proj_icon
                                                        size=13
                                                        style="color: var(--accent-action); flex-shrink: 0;"
                                                    />
                                                    <span class="card-index">{primary_cat}</span>
                                                </div>
                                                {is_center.then(|| view! {
                                                    <span class="card-focus-indicator">"● ACTIVE FOCUS"</span>
                                                })}
                                            </div>
                                            <h3 class="card-title">{short_title.clone()}</h3>
                                            <span class="card-role">{proj.role}</span>
                                        </div>

                                        <div class="card-img-wrap curved-img-wrap">
                                            {if !cover_img.is_empty() {
                                                view! {
                                                    <img src=cover_img alt=proj.title loading="lazy" width="600" height="375" />
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div style="width: 100%; height: 100%; background: #111622;"></div>
                                                }.into_any()
                                            }}

                                            {honor.map(|h_text| {
                                                let badge_cls = format!("card-honor-badge {}", get_honor_badge_class(h_text));
                                                view! {
                                                    <div class="card-badge-row">
                                                        <span class=badge_cls title=h_text>{h_text}</span>
                                                    </div>
                                                }
                                            })}

                                            {(is_center && total_imgs > 1).then(|| {
                                                let short_for_dots = short_title.clone();
                                                view! {
                                                    <button
                                                        type="button"
                                                        class="card-photo-switcher prev-photo"
                                                        on:click=move |e| {
                                                            e.stop_propagation();
                                                            let next_img = (active_cover_idx + total_imgs - 1) % total_imgs;
                                                            update_card_cover(proj.id, next_img, proj.title);
                                                        }
                                                        title="Previous Photo"
                                                        aria-label=prev_label.clone()
                                                    >
                                                        <SvgIcon kind=IconKind::ChevronLeft size=16 />
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="card-photo-switcher next-photo"
                                                        on:click=move |e| {
                                                            e.stop_propagation();
                                                            let next_img = (active_cover_idx + 1) % total_imgs;
                                                            update_card_cover(proj.id, next_img, proj.title);
                                                        }
                                                        title="Next Photo"
                                                        aria-label=next_label.clone()
                                                    >
                                                        <SvgIcon kind=IconKind::ChevronRight size=16 />
                                                    </button>
                                                    <div class="card-photo-dots" on:click=|e| e.stop_propagation()>
                                                        {(0..total_imgs).map(|p_idx| {
                                                            let dot_cls = if active_cover_idx == p_idx {
                                                                "card-photo-dot active"
                                                            } else {
                                                                "card-photo-dot"
                                                            };
                                                            let dot_title = format!("Photo {} of {total_imgs}", p_idx + 1);
                                                            let dot_aria = format!(
                                                                "Select photo {} of {total_imgs} for {short_for_dots}",
                                                                p_idx + 1
                                                            );
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class=dot_cls
                                                                    on:click=move |e| {
                                                                        e.stop_propagation();
                                                                        update_card_cover(proj.id, p_idx, proj.title);
                                                                    }
                                                                    title=dot_title
                                                                    aria-label=dot_aria
                                                                />
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                    <div class="card-photo-pill">
                                                        {format!("{}/{}", active_cover_idx + 1, total_imgs)}
                                                    </div>
                                                }
                                            })}
                                        </div>

                                        <div class="card-body curved-card-body">
                                            <p class="card-desc">{proj.desc}</p>

                                            <div class="card-tech-cloud">
                                                {proj.tech.iter().take(4).map(|t| view! {
                                                    <span class="card-tech-pill">{*t}</span>
                                                }).collect_view()}
                                                {(proj.tech.len() > 4).then(|| view! {
                                                    <span class="card-tech-pill">
                                                        {format!("+{}", proj.tech.len() - 4)}
                                                    </span>
                                                })}
                                            </div>

                                            <div class="card-footer-actions" on:click=|e| e.stop_propagation()>
                                                <button
                                                    type="button"
                                                    class="card-explore-btn"
                                                    on:click=move |_| {
                                                        selected_project.set(Some(proj));
                                                        active_modal_img.set(active_cover_idx);
                                                    }
                                                    aria-label=explore_label
                                                >
                                                    <SvgIcon kind=IconKind::Maximize2 size=14 />
                                                    <span>"Deep Dive Specs"</span>
                                                </button>

                                                <div class="card-links-group">
                                                    {proj.links.iter().map(|link| {
                                                        let aria = format!("{} ({short_title})", link.label);
                                                        view! {
                                                            <a
                                                                href=link.url
                                                                target="_blank"
                                                                rel="noopener noreferrer"
                                                                class="card-link-icon"
                                                                title=link.label
                                                                aria-label=aria
                                                            >
                                                                <SvgIcon kind=link_icon_kind(link) size=14 />
                                                            </a>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        </div>
                                    </article>
                                </div>
                            })
                        }).collect_view()
                    }}
                </div>

                <div class="carousel-3d-bottom-bar">
                    <button
                        type="button"
                        class="carousel-3d-side-btn"
                        on:click=move |_| handle_prev()
                        title="Previous Project"
                        aria-label="Previous project"
                    >
                        <SvgIcon kind=IconKind::ChevronLeft size=15 />
                        <span>"PREV"</span>
                    </button>

                    <button
                        type="button"
                        class="carousel-3d-counter-pill"
                        on:click=move |_| {
                            is_auto_play.update(|v| *v = !*v);
                            elapsed_secs.set(0);
                        }
                        title=move || if is_auto_play.get() {
                            "Click to pause autoplay (6s)"
                        } else {
                            "Click to start autoplay"
                        }
                        aria-label=move || if is_auto_play.get() {
                            "Pause autoplay (6s per project)"
                        } else {
                            "Start autoplay"
                        }
                    >
                        <span class="current" style="font-size: 0.74rem; letter-spacing: 0.06em;">
                            {move || if is_auto_play.get() { "AUTOPLAY" } else { "PAUSED" }}
                        </span>
                        <div
                            class=move || {
                                if is_auto_play.get() && !is_hovered.get() {
                                    "carousel-3d-reading-timer running"
                                } else {
                                    "carousel-3d-reading-timer paused"
                                }
                            }
                            aria-hidden="true"
                        />
                    </button>

                    <button
                        type="button"
                        class="carousel-3d-side-btn"
                        on:click=move |_| handle_next()
                        title="Next Project"
                        aria-label="Next project"
                    >
                        <span>"NEXT"</span>
                        <SvgIcon kind=IconKind::ChevronRight size=15 />
                    </button>
                </div>
            </div>

            <div class="container">
                <div class="carousel-progress-track">
                    <div
                        class="carousel-progress-bar"
                        style=move || {
                            let len = filtered_projects.get().len();
                            let pct = if len > 0 {
                                (((current_index.get() + 1) as f64 / len as f64) * 100.0)
                                    .round()
                                    .min(100.0) as u32
                            } else {
                                0
                            };
                            format!("width: {pct}%;")
                        }
                    />
                </div>
            </div>

            {move || selected_project.get().map(|proj| {
                let proj_icon = IconKind::from(proj.icon);
                let primary_cat = proj.categories.first().copied().unwrap_or("SYSTEM ARCHITECTURE");
                let honor = get_project_honor(proj.slug);
                let total_imgs = proj.images.len();

                view! {
                    <div
                        class="modal-backdrop"
                        on:click=move |_| selected_project.set(None)
                        role="presentation"
                    >
                        <div
                            class="modal-container"
                            on:click=|e| e.stop_propagation()
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="modal-project-title"
                        >
                            <div class="modal-header">
                                <div>
                                    <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.35rem;">
                                        <SvgIcon
                                            kind=proj_icon
                                            size=14
                                            style="color: var(--accent-action); flex-shrink: 0;"
                                        />
                                        <span class="card-index" style="margin: 0;">
                                            {format!("SPECIFICATION ARCHIVE · {primary_cat}")}
                                        </span>
                                    </div>
                                    <h2 id="modal-project-title" class="modal-title" style="font-size: 1.65rem; font-weight: 800; color: #ffffff;">
                                        {proj.title}
                                    </h2>
                                    <span style="font-size: 0.85rem; color: #cbd5e1; display: block; margin-bottom: 0.4rem;">
                                        {proj.role}
                                    </span>
                                    {honor.map(|h_text| {
                                        let cls = format!("card-honor-badge {}", get_honor_badge_class(h_text));
                                        view! {
                                            <span class=cls style="max-width: 100%; margin-top: 0.25rem;">
                                                {h_text}
                                            </span>
                                        }
                                    })}
                                </div>
                                <button
                                    type="button"
                                    class="modal-close-btn"
                                    on:click=move |_| selected_project.set(None)
                                    aria-label="Close project specifications modal (or press Escape)"
                                >
                                    <SvgIcon kind=IconKind::X size=18 />
                                </button>
                            </div>

                            <div class="modal-content-body">
                                {(total_imgs > 0).then(|| view! {
                                    <div style="margin-bottom: 2rem;">
                                        <div style="border-radius: 16px; overflow: hidden; border: 1px solid var(--border-subtle); margin-bottom: 0.75rem; aspect-ratio: 16/9; background: #090b10; position: relative;">
                                            <img
                                                src=move || {
                                                    let idx = active_modal_img.get();
                                                    proj.images.get(idx).or_else(|| proj.images.first()).copied().unwrap_or("")
                                                }
                                                alt=format!("Project detail: {}", proj.title)
                                                width="800"
                                                height="450"
                                                style="width: 100%; height: 100%; object-fit: contain;"
                                            />

                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let img_idx = active_modal_img.get_untracked();
                                                    update_card_cover(proj.id, img_idx, proj.title);
                                                }
                                                aria-label=move || {
                                                    let is_sel = card_cover_indexes.get().get(&proj.id).copied().unwrap_or(0) == active_modal_img.get();
                                                    if is_sel { "Selected outer cover photo" } else { "Set as outer cover photo" }
                                                }
                                                style=move || {
                                                    let is_sel = card_cover_indexes.get().get(&proj.id).copied().unwrap_or(0) == active_modal_img.get();
                                                    let bg = if is_sel { "var(--accent-action)" } else { "rgba(11, 19, 43, 0.9)" };
                                                    let col = if is_sel { "#0b132b" } else { "#ffffff" };
                                                    format!(
                                                        "position: absolute; bottom: 1rem; right: 1rem; padding: 0.45rem 0.9rem; border-radius: var(--radius-lg); background: {bg}; color: {col}; border: 1px solid rgba(255, 255, 255, 0.15); font-size: 0.75rem; font-weight: 700; display: flex; align-items: center; gap: 0.4rem; cursor: pointer; backdrop-filter: blur(8px); transition: all 0.2s ease;"
                                                    )
                                                }
                                            >
                                                {move || {
                                                    let is_sel = card_cover_indexes.get().get(&proj.id).copied().unwrap_or(0) == active_modal_img.get();
                                                    if is_sel {
                                                        view! {
                                                            <SvgIcon kind=IconKind::Check size=14 />
                                                            <span>"Selected Cover Photo"</span>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <SvgIcon kind=IconKind::Image size=14 />
                                                            <span>"Set as Outer Cover"</span>
                                                        }.into_any()
                                                    }
                                                }}
                                            </button>
                                        </div>

                                        {(total_imgs > 1).then(|| view! {
                                            <div style="display: flex; gap: 0.5rem; overflow-x: auto; padding-bottom: 0.5rem;">
                                                {proj.images.iter().enumerate().map(|(i_idx, img_src)| {
                                                    let thumb_aria = format!("Select thumbnail photo {} of {total_imgs} for {}", i_idx + 1, proj.title);
                                                    let thumb_alt = format!("Thumbnail {}: {}", i_idx + 1, proj.title);
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| active_modal_img.set(i_idx)
                                                            aria-label=thumb_aria
                                                            style=move || {
                                                                let border = if active_modal_img.get() == i_idx {
                                                                    "2px solid var(--accent-action)"
                                                                } else {
                                                                    "1px solid rgba(255, 255, 255, 0.12)"
                                                                };
                                                                format!(
                                                                    "width: 80px; height: 52px; border-radius: 8px; overflow: hidden; border: {border}; background: #050a16; padding: 0; cursor: pointer; position: relative; flex-shrink: 0;"
                                                                )
                                                            }
                                                        >
                                                            <img
                                                                src=*img_src
                                                                alt=thumb_alt.clone()
                                                                width="80"
                                                                height="52"
                                                                style="width: 100%; height: 100%; object-fit: cover;"
                                                            />
                                                            {move || {
                                                                let is_cover = card_cover_indexes.get().get(&proj.id).copied().unwrap_or(0) == i_idx;
                                                                is_cover.then(|| view! {
                                                                    <span style="position: absolute; top: 2px; right: 2px; width: 8px; height: 8px; border-radius: 50%; background: var(--accent-action);"></span>
                                                                })
                                                            }}
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        })}
                                    </div>
                                })}

                                <div class="modal-section-block">
                                    <h4 class="modal-section-title">"System Architecture Overview"</h4>
                                    <p style="color: #cbd5e1; font-size: 0.94rem; line-height: 1.65;">
                                        {proj.details.overview}
                                    </p>
                                </div>

                                <div class="modal-section-block">
                                    <h4 class="modal-section-title">"Engineered Capabilities"</h4>
                                    <ul class="modal-features-list">
                                        {proj.details.features.iter().map(|feat| view! {
                                            <li class="modal-feature-item">
                                                <SvgIcon kind=IconKind::CheckCircle size=16 class="modal-feature-bullet" />
                                                <span>{*feat}</span>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                </div>

                                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 1.25rem; margin-bottom: 1.75rem;">
                                    <div style="background: rgba(239, 68, 68, 0.05); border: 1px solid rgba(239, 68, 68, 0.2); border-radius: 12px; padding: 1.25rem;">
                                        <span style="font-size: 0.75rem; font-weight: 700; color: #f87171; text-transform: uppercase; letter-spacing: 0.05em; display: block; margin-bottom: 0.4rem;">
                                            "Engineering Challenge"
                                        </span>
                                        <p style="font-size: 0.86rem; color: #cbd5e1; line-height: 1.55;">
                                            {proj.details.challenges}
                                        </p>
                                    </div>

                                    <div style="background: rgba(16, 185, 129, 0.05); border: 1px solid rgba(16, 185, 129, 0.2); border-radius: 12px; padding: 1.25rem;">
                                        <span style="font-size: 0.75rem; font-weight: 700; color: #34d399; text-transform: uppercase; letter-spacing: 0.05em; display: block; margin-bottom: 0.4rem;">
                                            "Architected Solution"
                                        </span>
                                        <p style="font-size: 0.86rem; color: #cbd5e1; line-height: 1.55;">
                                            {proj.details.solution}
                                        </p>
                                    </div>
                                </div>

                                <div class="modal-section-block">
                                    <h4 class="modal-section-title">"Technology Stack & Frameworks"</h4>
                                    <div style="display: flex; flex-wrap: wrap; gap: 0.5rem;">
                                        {proj.tech.iter().map(|t| view! {
                                            <span style="padding: 0.35rem 0.75rem; background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.15); border-radius: var(--radius-sm); font-size: 0.8rem; color: #cbd5e1; font-weight: 500;">
                                                {*t}
                                            </span>
                                        }).collect_view()}
                                    </div>
                                </div>

                                {(!proj.links.is_empty()).then(|| view! {
                                    <div style="display: flex; gap: 0.75rem; flex-wrap: wrap; padding-top: 1.5rem; border-top: 1px solid var(--border-subtle); margin-top: 2rem;">
                                        {proj.links.iter().map(|link| view! {
                                            <a
                                                href=link.url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class="btn btn-primary btn-sm"
                                                style="text-decoration: none; display: inline-flex; align-items: center; gap: 0.45rem;"
                                            >
                                                <SvgIcon kind=link_icon_kind(link) size=15 />
                                                <span>{link.label}</span>
                                                <SvgIcon kind=IconKind::ArrowUpRight size=13 />
                                            </a>
                                        }).collect_view()}
                                    </div>
                                })}
                            </div>
                        </div>
                    </div>
                }
            })}

            {move || toast_message.get().map(|msg| view! {
                <div class="save-toast-pill" role="status" aria-live="polite">
                    <SvgIcon kind=IconKind::CheckCircle size=16 style="color: #4ade80;" />
                    <span>{msg}</span>
                </div>
            })}
        </section>
    }
}
