use leptos::prelude::*;

use super::icons::{IconKind, SvgIcon};

struct Capability {
    title: &'static str,
    badge: &'static str,
    icon: IconKind,
    desc: &'static str,
    tags: &'static [&'static str],
    specialty: &'static str,
}

const CAPABILITIES: &[Capability] = &[
    Capability {
        title: "Machine Learning & Computer Vision",
        badge: "Applied Intelligence",
        icon: IconKind::Brain,
        desc: "Architecting density map regression (MCNN/CSRNet) for crowd counting, sequential LSTM models for oceanography, hybrid visual classification (GLCM & Wavelet 2D + SVM), and generative AI production workflows.",
        tags: &["TensorFlow", "Keras", "OpenCV", "Scikit-Learn", "MCNN / CSRNet", "LSTM Networks", "SVM", "ComfyUI & Dify", "Gemini API"],
        specialty: "Vision Pipelines & Neural Modeling",
    },
    Capability {
        title: "IoT Firmware & Embedded Telemetry",
        badge: "Edge Hardware",
        icon: IconKind::Cpu,
        desc: "Engineering microcontroller hardware telemetry (ESP32 / Arduino), polynomial curve calibration for analog water sensors (pH, turbidity, temp), circular flash buffer failovers, and real-time cloud data pipelines.",
        tags: &["ESP32", "Arduino C/C++", "Circular Flash Buffer", "Polynomial Calibration", "Telemetry Protocol", "Real-Time Sync"],
        specialty: "Hardware-to-Cloud Edge Pipelines",
    },
    Capability {
        title: "Data Science & Geospatial Intelligence",
        badge: "Spatial Analytics",
        icon: IconKind::Database,
        desc: "Processing regional spatial datasets, developing interactive WebGIS platforms, analyzing educational and disaster infrastructure disparity, and computing spatial regression statistics.",
        tags: &["Python", "Pandas", "NumPy", "GeoJSON", "Leaflet", "Folium GIS", "Spatial Disparity", "Statistical Modeling"],
        specialty: "Geospatial & Spatial Intelligence",
    },
    Capability {
        title: "Web & Enterprise Systems",
        badge: "Production Systems",
        icon: IconKind::Globe,
        desc: "Building high-performance production web applications, decision support systems (PROMETHEE DSS), enterprise advertising APIs (Meta Ads API & Google Ads API), and relational/realtime databases.",
        tags: &["React", "Astro", "Next.js", "Laravel (PHP)", "REST APIs", "Meta Ads API", "Google Ads API", "MySQL & Firebase"],
        specialty: "Scalable Enterprise Web Architecture",
    },
    Capability {
        title: "Workflow, Prototyping & Cloud Infrastructure",
        badge: "DevOps & Tooling",
        icon: IconKind::Wrench,
        desc: "Git versioning rigor, precision UI/UX design in Figma, cloud production deployment on Vercel, and computational execution in Linux and Google Colab environments.",
        tags: &["Git & GitHub", "Figma UI/UX", "Linux Environment", "Vercel", "HuggingFace Spaces", "Google Colab", "Vite"],
        specialty: "Rapid Prototyping & Deployment Flow",
    },
];

#[component]
pub fn PutureSkillsStack() -> impl IntoView {
    view! {
        <section class="skills-stack-section" id="skills" aria-labelledby="skills-heading" data-chapter="skills">
            <div class="container">
                <div class="section-head" data-in="" style="margin-bottom: 3.5rem;">
                    <div class="kicker">"Core Technical Pillars"</div>
                    <h2 class="section-title" id="skills-heading" style="letter-spacing: -0.035em;">
                        "Engineering Capabilities & Stack"
                    </h2>
                    <p class="section-subtitle">
                        "Proven core technical pillars: edge microcontroller hardware telemetry, applied machine learning neural modeling, and distributed geospatial data platforms."
                    </p>
                </div>

                <div class="skills-stack-wrapper">
                    <div class="skills-stack-deck">
                        {CAPABILITIES.iter().enumerate().map(|(idx, cap)| {
                            let is_even = idx % 2 == 1;
                            let card_class = if is_even { "stack-card is-right" } else { "stack-card is-left" };
                            let inner_class = if is_even { "stack-card__inner is-reversed" } else { "stack-card__inner" };
                            let dir = if is_even { "1" } else { "-1" };
                            view! {
                                <article
                                    class=card_class
                                    data-parallax-type="stagger"
                                    data-parallax-speed="28"
                                    data-parallax-dir=dir
                                    aria-label=cap.title
                                >
                                    <div class=inner_class>
                                        <div class="stack-card__visual">
                                            <span class="stack-card__visual-tag">{cap.badge}</span>
                                            <div class="stack-card__icon-tile">
                                                <SvgIcon kind=cap.icon size=32 stroke_width="1.75" />
                                            </div>
                                        </div>

                                        <div class="stack-card__content">
                                            <h3 class="stack-card__title">{cap.title}</h3>
                                            <p class="stack-card__desc">{cap.desc}</p>

                                            <div class="stack-card__tags">
                                                {cap.tags.iter().map(|tag| view! {
                                                    <span class="stack-card__tag">{*tag}</span>
                                                }).collect_view()}
                                            </div>

                                            <div class="stack-card__footer">
                                                <div class="stack-card__status">
                                                    <span class="stack-card__status-dot"></span>
                                                    <span>{cap.specialty}</span>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </article>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}
