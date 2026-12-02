use leptos::prelude::*;

use crate::engine::runtime::init_runtime;

use super::about_education::AboutEducation;
use super::contact_section::ContactSection;
use super::creative_media::CreativeMedia;
use super::footer::Footer;
use super::hero::Hero;
use super::methodology_impact::MethodologyImpact;
use super::navbar::Navbar;
use super::project_carousel::TomDeKoningCarousel;
use super::skills_stack::PutureSkillsStack;

#[component]
pub fn App() -> impl IntoView {
    Effect::new(move |_| {
        init_runtime();
    });

    view! {
        <a href="#main-content" class="skip-to-content">"Skip to main content"</a>

        <div class="three-space-container" id="three-space-container" aria-hidden="true">
            <canvas id="three-space-canvas"></canvas>
        </div>

        <div class="puture-cursor-dot" id="puture-cursor-dot" aria-hidden="true"></div>
        <div class="puture-cursor-label" id="puture-cursor-label" aria-hidden="true">
            <span id="cursor-label-text">"EXPLORE"</span>
        </div>

        <div class="cursor-glow-spotlight" id="cursor-glow-spotlight" aria-hidden="true"></div>

        <div class="site-content">
            <Navbar />
            <main id="main-content" tabindex="-1">
                <Hero />
                <AboutEducation />
                <TomDeKoningCarousel />
                <PutureSkillsStack />
                <MethodologyImpact />
                <CreativeMedia />
                <ContactSection />
            </main>
            <Footer />
        </div>

        <div class="puture-hud" id="puture-chapter-hud" aria-hidden="true">
            <span class="puture-hud-dot" aria-hidden="true"></span>
            <span class="puture-hud-name" id="hud-chapter-name">"ABOUT"</span>
        </div>
    }
}
