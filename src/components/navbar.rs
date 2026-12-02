use leptos::prelude::*;

use super::icons::{IconKind, SvgIcon};

#[component]
pub fn Navbar() -> impl IntoView {
    view! {
        <header class="nav-wrapper">
            <div class="container">
                <nav class="nav-container" aria-label="Main Navigation">
                    <a href="#home" class="nav-brand" aria-label="Varizky Naldiba Rimra - Home">
                        <span
                            class="brand-text"
                            style="font-weight: 800; letter-spacing: -0.03em; font-size: 1.15rem; color: #ffffff;"
                        >
                            "Varizky Naldiba"
                        </span>
                    </a>

                    <ul class="nav-links">
                        <li><a href="#about" class="nav-link" data-cursor="ABOUT">"About"</a></li>
                        <li><a href="#projects" class="nav-link" data-cursor="PROJECTS">"Projects"</a></li>
                        <li><a href="#skills" class="nav-link" data-cursor="CAPABILITIES">"Capabilities"</a></li>
                        <li><a href="#methodology" class="nav-link" data-cursor="PROCESS">"Process"</a></li>
                        <li><a href="#creative" class="nav-link" data-cursor="MEDIA">"Media"</a></li>
                        <li><a href="#contact" class="nav-link" data-cursor="CONTACT">"Contact"</a></li>
                    </ul>

                    <div class="nav-cta-row">
                        <a
                            href="/CV - Varizky Naldiba Rimra.pdf"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="btn btn-primary btn-sm desktop-only"
                            style="background: var(--accent-action); color: #0b132b !important; border: 1px solid var(--accent-action); border-radius: var(--radius-lg); font-weight: 700;"
                            title="Download Curriculum Vitae (PDF)"
                            aria-label="Download Curriculum Vitae (PDF)"
                            data-cursor="CV PDF"
                        >
                            <SvgIcon kind=IconKind::FileText size=13 />
                            <span>"CV (PDF)"</span>
                            <SvgIcon kind=IconKind::ArrowUpRight size=13 />
                        </a>
                    </div>
                </nav>
            </div>
        </header>
    }
}
