use leptos::prelude::*;

use super::icons::{IconKind, SvgIcon};

struct PipelineStep {
    stage: &'static str,
    title: &'static str,
    icon: IconKind,
    desc: &'static str,
    speed: &'static str,
}

struct MetricItem {
    val: &'static str,
    label: &'static str,
    sub: &'static str,
}

const PIPELINE_STEPS: &[PipelineStep] = &[
    PipelineStep {
        stage: "Edge Hardware",
        title: "Sensing & Hardware Calibration",
        icon: IconKind::Cpu,
        desc: "Analog signal acquisition from subsea probes, real-time temperature compensation, and polynomial calibration curve derivation for pH and turbidity sensors.",
        speed: "-0.08",
    },
    PipelineStep {
        stage: "Intelligence",
        title: "Data Preprocessing & Deep Learning",
        icon: IconKind::Database,
        desc: "Multi-scale spatial feature extraction (MCNN, GLCM, Wavelet), time-series noise filtering, and recurrent neural network (LSTM) training for yield forecasting.",
        speed: "0.0",
    },
    PipelineStep {
        stage: "Infrastructure",
        title: "Cloud Sync, WebGIS & Decision Support",
        icon: IconKind::Server,
        desc: "ESP32 circular ring buffer failover to local flash, real-time cloud datastore synchronization, performant GeoJSON rendering, and PROMETHEE DSS algorithms.",
        speed: "0.08",
    },
];

const METRICS: &[MetricItem] = &[
    MetricItem { val: "Production", label: "Engineered Systems", sub: "ML, IoT, WebGIS & Enterprise" },
    MetricItem { val: "5th Place", label: "National LKTI Honor", sub: "TFS 2026 (Director SK Polinema)" },
    MetricItem { val: "Recognized", label: "National Awards", sub: "National Competitions & BRIN Research" },
    MetricItem { val: "Phase 2", label: "Research Grant", sub: "PKM-GFT Polinema 2026" },
];

#[component]
pub fn MethodologyImpact() -> impl IntoView {
    view! {
        <section class="section-padding" id="methodology" aria-labelledby="methodology-title" data-chapter="methodology">
            <div class="container" data-in="">
                <div class="section-head center">
                    <div class="kicker">"Engineering Workflow & Impact"</div>
                    <h2 class="section-title" id="methodology-title" style="letter-spacing: -0.035em;">
                        "From concept to hardware that works in the field."
                    </h2>
                    <p class="section-subtitle">
                        "An end-to-end engineering methodology ensuring field hardware reliability and machine learning predictive precision."
                    </p>
                </div>

                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); gap: 1.5rem; margin-bottom: 3.5rem;">
                    {PIPELINE_STEPS.iter().map(|step| view! {
                        <div
                            class="feature-card"
                            style="padding: 1.5rem; justify-content: flex-start;"
                            data-parallax-speed=step.speed
                        >
                            <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 1.25rem;">
                                <span style="font-family: var(--font-mono); font-size: 0.72rem; font-weight: 700; color: var(--accent-action); background: rgba(212, 255, 0, 0.1); border: 1px solid rgba(212, 255, 0, 0.25); padding: 0.2rem 0.6rem; border-radius: 4px; letter-spacing: 0.05em; text-transform: uppercase;">
                                    {format!("STAGE // {}", step.stage)}
                                </span>
                                <div
                                    style="width: 38px; height: 38px; border-radius: 10px; background: rgba(14, 165, 233, 0.12); border: 1px solid rgba(14, 165, 233, 0.35); display: flex; align-items: center; justify-content: center; color: #ffffff;"
                                    aria-hidden="true"
                                >
                                    <SvgIcon kind=step.icon size=18 />
                                </div>
                            </div>

                            <h3 style="font-size: 1.15rem; font-weight: 800; color: #ffffff; margin-bottom: 0.65rem; line-height: 1.35; letter-spacing: -0.02em;">
                                {step.title}
                            </h3>
                            <p style="font-size: 0.86rem; color: #cbd5e1; line-height: 1.65;">
                                {step.desc}
                            </p>
                        </div>
                    }).collect_view()}
                </div>

                <div class="metrics-strip" data-parallax-speed="0.05">
                    {METRICS.iter().map(|m| view! {
                        <div class="metric-box">
                            <div class="metric-val">{m.val}</div>
                            <div class="metric-label">{m.label}</div>
                            <div style="font-size: 0.72rem; color: #cbd5e1; margin-top: 0.2rem;">{m.sub}</div>
                        </div>
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}
