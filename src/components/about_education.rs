use leptos::prelude::*;

use super::icons::{IconKind, SvgIcon};

struct Experience {
    role: &'static str,
    organization: &'static str,
    exp_type: &'static str,
    period: &'static str,
    desc: &'static str,
    skills: &'static [&'static str],
    icon: IconKind,
}

struct Honor {
    badge: &'static str,
    title: &'static str,
    sk: Option<&'static str>,
    category: &'static str,
}

const EXPERIENCES: &[Experience] = &[
    Experience {
        role: "AI & Full-Stack Developer Intern",
        organization: "PT Naraya Telematika",
        exp_type: "Industrial Internship",
        period: "July 2026 – Present",
        desc: "Engineered generative AI animation production pipelines integrating ComfyUI and Dify workflows, while architecting and implementing an Ads Manager web platform integrated directly with Meta Ads API and Google Ads API.",
        skills: &["ComfyUI", "Dify", "Generative AI", "Meta Ads API", "Google Ads API", "Full-Stack Web"],
        icon: IconKind::Building2,
    },
    Experience {
        role: "IT & WebGIS Production Developer",
        organization: "National Research and Innovation Agency (BRIN) × Polinema",
        exp_type: "Applied Research Fellowship",
        period: "May – July 2026",
        desc: "Developed the production WebGIS platform SIMOJANG Brantas for early flood warning in the Upper Brantas Watershed. Integrated BMKG radar telemetry, BPBD spatial risk datasets, and optimized GeoJSON rendering pipelines.",
        skills: &["WebGIS", "Leaflet", "GeoJSON", "Spatial DB", "BMKG Radar"],
        icon: IconKind::Building2,
    },
    Experience {
        role: "Cook & Operations",
        organization: "Commercial Hospitality & Operations Sector",
        exp_type: "Commercial Operations",
        period: "2025",
        desc: "Managed high-velocity commercial kitchen workflows, presentation quality consistency, ingredient inventory flow, and zero-tolerance precision operational standards.",
        skills: &["Operational Rigor", "High-Pace Execution", "Quality Control", "Inventory Flow"],
        icon: IconKind::Briefcase,
    },
];

const HONORS: &[Honor] = &[
    Honor {
        badge: "National 5th Place (Consolation 2)",
        title: "Techno Fair and Seminar (TFS) 2026 — CatfishCare",
        sk: Some("SK Direktur Polinema No. 27881/PL2.3/KM/2026"),
        category: "National Scientific Paper Competition",
    },
    Honor {
        badge: "Phase 2 Grantee",
        title: "PKM-GFT POLINEMA 2026 — Smart Aquaculture Intelligence System (SAIS)",
        sk: Some("SK No. 40/WADIR.III/KM/2026"),
        category: "National Student Creativity Program",
    },
    Honor {
        badge: "National Finalist",
        title: "Intelecta Cup 2025 — Agroclimatology Time-Series Weather Forecasting",
        sk: None,
        category: "National Data Science Competition",
    },
    Honor {
        badge: "National Finalist",
        title: "Techno Fair and Seminar (TFS) 2025 — AlgaSense",
        sk: Some("SK Direktur Polinema No. 16002/PL2.3/KM/2025"),
        category: "National Scientific Paper Competition",
    },
    Honor {
        badge: "Selected Competitor",
        title: "Hology 8.0 (2025) Data Mining — Crowd Density Estimation",
        sk: None,
        category: "National Data Mining Competition",
    },
    Honor {
        badge: "Selected Competitor",
        title: "Jatim Datathon 2025 — SLB Spatial Disparity Analysis",
        sk: None,
        category: "East Java Data Analytics Competition",
    },
];

fn get_exp_badge_class(exp_type: &str) -> &'static str {
    if exp_type.contains("Industr") {
        "exp-badge exp-badge-industry"
    } else if exp_type.contains("Research") || exp_type.contains("Riset") {
        "exp-badge exp-badge-research"
    } else {
        "exp-badge exp-badge-commercial"
    }
}

#[component]
pub fn AboutEducation() -> impl IntoView {
    view! {
        <section class="section-padding" id="about" aria-labelledby="about-title" data-chapter="about">
            <div class="container">
                <div class="section-head" data-in="" style="margin-bottom: 3.5rem;">
                    <div class="kicker">"About Me // Engineering Background"</div>
                    <h2 class="section-title" id="about-title" style="letter-spacing: -0.035em;">
                        "About Me & Applied Engineering"
                    </h2>
                    <p class="section-subtitle">
                        "A synthesis of academic discipline in Informatics Engineering (Polinema), applied institutional research, and production field execution."
                    </p>
                </div>

                <div class="dossier-layout-grid">
                    <aside class="dossier-portrait-card" data-parallax-speed="0.04" data-parallax-mouse="0.02">
                        <span class="hero-card-crosshair tl">"+"</span>
                        <span class="hero-card-crosshair tr">"+"</span>
                        <span class="hero-card-crosshair bl">"+"</span>
                        <span class="hero-card-crosshair br">"+"</span>

                        <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 1rem; padding-bottom: 0.65rem; border-bottom: 1px solid rgba(255, 255, 255, 0.12); gap: 0.5rem;">
                            <span style="font-family: var(--font-mono); font-size: 0.66rem; color: var(--accent-action); font-weight: 700; letter-spacing: 0.06em; white-space: nowrap;">
                                "SYS // ABOUT · PROFILE"
                            </span>
                            <span style="font-family: var(--font-mono); font-size: 0.65rem; color: #94a3b8; white-space: nowrap;">
                                "MALANG · 112.61° E, 7.94° S"
                            </span>
                        </div>

                        <div class="dossier-img-box">
                            <img
                                src="/assets/image/saya.jpg?v=2"
                                alt="Official portrait of Varizky Naldiba Rimra"
                                width="450"
                                height="450"
                                loading="eager"
                                fetchpriority="high"
                                decoding="async"
                                data-parallax-inner="0.22"
                            />
                        </div>

                        <div style="margin-top: 1.25rem;">
                            <h3 style="font-size: 1.25rem; font-weight: 800; color: #ffffff; margin-bottom: 0.25rem;">
                                "Varizky Naldiba Rimra"
                            </h3>
                            <span style="font-family: var(--font-mono); font-size: 0.8rem; color: var(--accent-action); font-weight: 700; display: block; margin-bottom: 0.75rem;">
                                "Applied ML & Distributed Systems Engineer"
                            </span>

                            <div style="display: flex; flex-direction: column; gap: 0.4rem; padding-top: 0.75rem; border-top: 1px solid rgba(255, 255, 255, 0.1); font-size: 0.82rem; color: #cbd5e1;">
                                <div style="display: flex; align-items: center; gap: 0.5rem;">
                                    <SvgIcon kind=IconKind::GraduationCap size=15 color="var(--accent-action)" />
                                    <span>"State Polytechnic of Malang"</span>
                                </div>
                                <div style="display: flex; align-items: center; gap: 0.5rem;">
                                    <SvgIcon kind=IconKind::MapPin size=15 color="var(--accent-action)" />
                                    <span>"Malang, East Java, Indonesia"</span>
                                </div>
                            </div>

                            <div style="display: flex; gap: 0.6rem; margin-top: 1.25rem; flex-wrap: wrap;">
                                <a
                                    href="/CV - Varizky Naldiba Rimra.pdf"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="btn btn-primary btn-sm"
                                    style="background: var(--accent-action); color: #0b132b !important; border: 1px solid var(--accent-action); border-radius: var(--radius-lg); padding: 0.45rem 0.9rem; font-weight: 700;"
                                    aria-label="Download Curriculum Vitae (PDF)"
                                    data-cursor="CV PDF"
                                >
                                    <SvgIcon kind=IconKind::FileText size=14 />
                                    <span>"CV (PDF)"</span>
                                </a>
                                <a
                                    href="https://github.com/VarizkyNaldiba"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="btn-channel-icon"
                                    title="GitHub Profile"
                                    aria-label="Visit Varizky Naldiba's GitHub profile in a new tab"
                                    data-cursor="GITHUB"
                                >
                                    <SvgIcon kind=IconKind::Github size=16 />
                                </a>
                                <a
                                    href="https://www.linkedin.com/in/varizkynaldiba/"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="btn-channel-icon"
                                    title="LinkedIn Profile"
                                    aria-label="Visit Varizky Naldiba's LinkedIn profile in a new tab"
                                    data-cursor="LINKEDIN"
                                >
                                    <SvgIcon kind=IconKind::Linkedin size=16 />
                                </a>
                                <a
                                    href="mailto:varizkynr@gmail.com"
                                    class="btn-channel-icon"
                                    title="Direct Email Inquiry"
                                    aria-label="Send email inquiry to Varizky Naldiba"
                                    data-cursor="EMAIL"
                                >
                                    <SvgIcon kind=IconKind::Mail size=16 />
                                </a>
                            </div>
                        </div>
                    </aside>

                    <div class="dossier-content-col" data-in="" data-parallax-speed="0.05">
                        <div class="glass-card" style="margin-bottom: 2rem;">
                            <h3 style="font-size: 1.35rem; font-weight: 800; color: #ffffff; margin-bottom: 1rem; letter-spacing: -0.02em;">
                                "Bridging Physical Edge Hardware, Geospatial Data, and Applied Machine Learning."
                            </h3>
                            <p style="color: #cbd5e1; line-height: 1.7; margin-bottom: 1rem; font-size: 0.94rem;">
                                "I am an Informatics Engineering (D4) undergraduate at "
                                <strong>"State Polytechnic of Malang"</strong>
                                ". My engineering philosophy is rooted in "
                                <em>"Project-Based Engineering"</em>
                                " and concrete problem solving: calibrating underwater electrochemical water quality sensors for aquaculture, mapping regional flood risks with BRIN, and engineering distributed generative AI animation pipelines."
                            </p>
                            <p style="color: #cbd5e1; line-height: 1.7; font-size: 0.94rem;">
                                "My prior operational background before engineering instilled a rigorous work ethic: thriving under high-pressure constraints, enforcing zero-tolerance precision, and ensuring every system performs reliably in production."
                            </p>

                            <div class="education-callout" style="margin-top: 1.5rem;">
                                <div class="edu-icon-wrap" style="background: rgba(212, 255, 0, 0.1); border: 1px solid rgba(212, 255, 0, 0.28); color: var(--accent-action);">
                                    <SvgIcon kind=IconKind::BookOpen size=20 />
                                </div>
                                <div>
                                    <span style="display: block; font-size: 0.95rem; font-weight: 700; color: #ffffff;">
                                        "Bachelor of Applied Informatics (D4 Teknik Informatika)"
                                    </span>
                                    <span style="display: block; font-size: 0.82rem; color: var(--accent-action); font-weight: 600; margin-top: 0.2rem;">
                                        "State Polytechnic of Malang · 2022 – Present"
                                    </span>
                                    <span style="display: block; font-size: 0.8rem; color: #cbd5e1; margin-top: 0.35rem;">
                                        "Core Engineering Focus: Applied Machine Learning, IoT Embedded Firmware, Geospatial Analytics & WebGIS"
                                    </span>
                                </div>
                            </div>
                        </div>

                        <div class="glass-card" style="margin-bottom: 2rem;">
                            <div style="display: flex; align-items: center; gap: 0.75rem; margin-bottom: 1.5rem;">
                                <div style="width: 36px; height: 36px; border-radius: 50%; background: rgba(212, 255, 0, 0.12); border: 1px solid rgba(212, 255, 0, 0.3); display: flex; align-items: center; justify-content: center; color: var(--accent-action);">
                                    <SvgIcon kind=IconKind::Briefcase size=16 />
                                </div>
                                <div>
                                    <h3 style="font-size: 1.15rem; font-weight: 800; color: #ffffff;">"Applied Engineering Experience"</h3>
                                    <span style="font-size: 0.75rem; color: #94a3b8;">"Industrial Internship, Institutional Research & Commercial Systems"</span>
                                </div>
                            </div>

                            <div class="experience-list">
                                {EXPERIENCES.iter().map(|exp| {
                                    view! {
                                        <div class="experience-item">
                                            <div class="exp-icon-wrap">
                                                <SvgIcon kind=exp.icon size=15 />
                                            </div>
                                            <div style="flex: 1; min-width: 0;">
                                                <div style="display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap; margin-bottom: 0.35rem;">
                                                    <span class=get_exp_badge_class(exp.exp_type)>
                                                        {exp.exp_type}
                                                    </span>
                                                    <span style="font-family: var(--font-mono); font-size: 0.72rem; color: var(--accent-action); font-weight: 600; display: inline-flex; align-items: center; gap: 0.35rem;">
                                                        <SvgIcon kind=IconKind::Calendar size=12 />
                                                        {exp.period}
                                                    </span>
                                                </div>
                                                <h4 style="font-size: 0.92rem; font-weight: 700; color: #ffffff; margin-bottom: 0.15rem;">
                                                    {exp.role}
                                                </h4>
                                                <div style="font-size: 0.8rem; font-weight: 600; color: #94a3b8; margin-bottom: 0.4rem;">
                                                    {exp.organization}
                                                </div>
                                                <p style="font-size: 0.82rem; color: #cbd5e1; line-height: 1.55; margin-bottom: 0.6rem;">
                                                    {exp.desc}
                                                </p>
                                                <div style="display: flex; flex-wrap: wrap; gap: 0.45rem; margin-top: 0.65rem;">
                                                    {exp.skills.iter().map(|skill| view! {
                                                        <span class="exp-skill-pill">{*skill}</span>
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="glass-card">
                            <div style="display: flex; align-items: center; gap: 0.75rem; margin-bottom: 1.5rem;">
                                <div style="width: 36px; height: 36px; border-radius: 50%; background: rgba(212, 255, 0, 0.12); border: 1px solid rgba(212, 255, 0, 0.3); display: flex; align-items: center; justify-content: center; color: var(--accent-action);">
                                    <SvgIcon kind=IconKind::Trophy size=16 />
                                </div>
                                <div>
                                    <h3 style="font-size: 1.15rem; font-weight: 800; color: #ffffff;">"Honors & Competitive Recognition"</h3>
                                    <span style="font-size: 0.75rem; color: #94a3b8;">"Verified National Honors & Research Awards"</span>
                                </div>
                            </div>

                            <div style="display: flex; flex-direction: column; gap: 1rem;">
                                {HONORS.iter().map(|h| view! {
                                    <div style="padding: 1rem; border-radius: var(--radius-md); background: rgba(5, 10, 22, 0.45); border: 1px solid rgba(255, 255, 255, 0.08);">
                                        <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.35rem; flex-wrap: wrap; gap: 0.5rem;">
                                            <span style="font-family: var(--font-mono); font-size: 0.72rem; font-weight: 700; color: var(--accent-action); background: rgba(212, 255, 0, 0.1); padding: 0.2rem 0.55rem; border-radius: 4px; border: 1px solid rgba(212, 255, 0, 0.25);">
                                                {h.badge}
                                            </span>
                                            <span style="font-size: 0.72rem; color: #94a3b8;">
                                                {h.category}
                                            </span>
                                        </div>
                                        <div style="font-size: 0.88rem; font-weight: 700; color: #ffffff; margin-bottom: 0.2rem;">
                                            {h.title}
                                        </div>
                                        {h.sk.map(|sk| view! {
                                            <div style="font-family: var(--font-mono); font-size: 0.72rem; color: #94a3b8;">
                                                {sk}
                                            </div>
                                        })}
                                    </div>
                                }).collect_view()}
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
