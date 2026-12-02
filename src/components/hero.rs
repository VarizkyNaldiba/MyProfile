use leptos::prelude::*;

use super::icons::{IconKind, SvgIcon};

#[component]
pub fn Hero() -> impl IntoView {
    view! {
        <section class="hero-section puture-hero" id="home" aria-labelledby="hero-title" data-chapter="about">
            <div class="container puture-hero-container">
                <div class="puture-hero-center" data-parallax-speed="-0.15" data-parallax-mouse="0.03">
                    <div style="font-family: var(--font-mono); font-size: clamp(0.85rem, 1.2vw, 1.05rem); color: var(--text-main); font-weight: 700; letter-spacing: 0.05em; margin-bottom: 0.75rem; text-transform: uppercase;">
                        "Applied Machine Learning & Distributed Systems Engineer"
                    </div>
                    <h1 class="puture-massive-title" id="hero-title">
                        <div class="emerge-line">
                            <span class="shell__word">
                                <span class="shell__char" style="animation-delay: 0.08s;">"Systems,"</span>
                            </span>
                        </div>
                        <div class="emerge-line">
                            <span class="shell__word">
                                <span class="shell__char highlight-blue" style="animation-delay: 0.22s;">"engineered."</span>
                            </span>
                        </div>
                    </h1>
                </div>

                <div class="puture-hero-bottom" data-parallax-speed="-0.07">
                    <div class="puture-hero-lede-col">
                        <p class="puture-hero-lede">
                            "Informatics Engineer (Politeknik Negeri Malang). Architecting end-to-end engineering pipelines: edge microcontroller sensor telemetry (ESP32), applied deep learning modeling (Computer Vision & LSTM), and production-grade spatial web platforms."
                        </p>
                    </div>

                    <div class="puture-hero-actions-col">
                        <div class="hero-actions" style="display: flex; flex-wrap: wrap; gap: 0.85rem; align-items: center;">
                            <a href="#projects" class="btn--puture-primary" data-cursor="PROJECTS">
                                <span>"Explore Projects"</span>
                                <SvgIcon kind=IconKind::ArrowRight size=16 />
                            </a>

                            <a
                                href="#about"
                                class="btn btn-ghost"
                                data-cursor="ABOUT"
                                style="border-radius: var(--radius-lg); border: 1px solid rgba(11, 19, 43, 0.25); color: var(--text-main); background: transparent;"
                            >
                                <span>"About"</span>
                            </a>

                            <a
                                href="#contact"
                                class="btn btn-ghost"
                                data-cursor="CONTACT"
                                style="border-radius: var(--radius-lg); border: 1px solid rgba(11, 19, 43, 0.25); color: var(--text-main); background: transparent;"
                            >
                                <SvgIcon kind=IconKind::Mail size=15 />
                                <span>"Contact"</span>
                            </a>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
