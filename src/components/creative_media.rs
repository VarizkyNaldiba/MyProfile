use leptos::prelude::*;

use super::icons::{IconKind, SvgIcon};

struct Channel {
    platform: &'static str,
    handle: &'static str,
    title: &'static str,
    desc: &'static str,
    url: &'static str,
    icon: IconKind,
    tags: &'static [&'static str],
    speed: &'static str,
}

const CHANNELS: &[Channel] = &[
    Channel {
        platform: "TikTok",
        handle: "@oryzasatirva",
        title: "Short-Form Motion Production & Visual Storytelling",
        desc: "Producing educational video content on game mechanics and dynamic motion graphics, optimizing pacing rhythm and short-form viewer retention.",
        url: "https://www.tiktok.com/@oryzasatirva",
        icon: IconKind::TikTok,
        tags: &["Motion Graphics", "Short-Form Video", "Audience Retention"],
        speed: "-0.06",
    },
    Channel {
        platform: "Bilibili",
        handle: "Space 1416802109",
        title: "Long-Form Video Documentation & Mechanics Breakdown",
        desc: "Publishing high-resolution documentary archives, tactical mechanics breakdowns, and comprehensive guides for the technical community.",
        url: "https://www.bilibili.tv/id/space/1416802109",
        icon: IconKind::Bilibili,
        tags: &["Long-Form Archive", "Game Mechanics", "Community Guides"],
        speed: "0.06",
    },
];

#[component]
pub fn CreativeMedia() -> impl IntoView {
    view! {
        <section class="section-padding" id="creative" aria-labelledby="creative-title" data-chapter="creative">
            <div class="container" data-in="">
                <div class="section-head center">
                    <div class="kicker">"Digital Media & Visual Engineering"</div>
                    <h2 class="section-title" id="creative-title">"Media Production & Distribution"</h2>
                    <p class="section-subtitle">
                        "Application of motion visual engineering, structured narrative design, and audience retention analytics across digital video channels."
                    </p>
                </div>

                <div class="creative-grid">
                    {CHANNELS.iter().map(|ch| {
                        let visit_title = format!("Visit {}", ch.platform);
                        let visit_aria = format!("Visit {} channel ({}) in a new tab", ch.platform, ch.handle);
                        let open_aria = format!("Open {} channel ({}) in a new tab", ch.platform, ch.handle);
                        let open_label = format!("Open {} Channel", ch.platform);
                        view! {
                            <div class="creative-portal-card" data-parallax-speed=ch.speed>
                                <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 1.5rem;">
                                    <div style="display: flex; align-items: center; gap: 0.85rem;">
                                        <div style="width: 44px; height: 44px; border-radius: 12px; background: rgba(14, 165, 233, 0.1); border: 1px solid rgba(14, 165, 233, 0.25); display: flex; align-items: center; justify-content: center; color: #ffffff;">
                                            <SvgIcon kind=ch.icon size=22 />
                                        </div>
                                        <div>
                                            <span style="display: block; font-size: 1rem; font-weight: 700; color: #ffffff;">{ch.platform}</span>
                                            <span style="display: block; font-size: 0.8rem; color: var(--accent-action); font-family: var(--font-mono); font-weight: 600;">{ch.handle}</span>
                                        </div>
                                    </div>
                                    <a
                                        href=ch.url
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="btn-channel-icon"
                                        title=visit_title
                                        aria-label=visit_aria
                                    >
                                        <SvgIcon kind=IconKind::ArrowUpRight size=16 />
                                    </a>
                                </div>

                                <h3 style="font-size: 1.15rem; font-weight: 700; color: #ffffff; margin-bottom: 0.5rem; line-height: 1.35;">
                                    {ch.title}
                                </h3>
                                <p style="font-size: 0.86rem; color: #cbd5e1; line-height: 1.6; margin-bottom: 1.5rem;">
                                    {ch.desc}
                                </p>

                                <div style="display: flex; flex-wrap: wrap; gap: 0.4rem; margin-top: auto; margin-bottom: 1.5rem;">
                                    {ch.tags.iter().map(|t| view! {
                                        <span class="skill-tag">{*t}</span>
                                    }).collect_view()}
                                </div>

                                <a
                                    href=ch.url
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="btn btn-primary"
                                    style="width: 100%; text-decoration: none;"
                                    aria-label=open_aria
                                >
                                    <span>{open_label}</span>
                                    <SvgIcon kind=IconKind::ArrowUpRight size=14 />
                                </a>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}
