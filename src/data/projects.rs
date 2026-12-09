#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectIcon {
    Droplet,
    Trophy,
    FileText,
    Map,
    Users,
    Thermometer,
    GraduationCap,
    Bot,
    Camera,
    ShieldAlert,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectLink {
    pub link_type: &'static str,
    pub label: &'static str,
    pub url: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectDetails {
    pub overview: &'static str,
    pub features: &'static [&'static str],
    pub challenges: &'static str,
    pub solution: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub id: u32,
    pub slug: &'static str,
    pub title: &'static str,
    pub role: &'static str,
    pub desc: &'static str,
    pub tech: &'static [&'static str],
    pub categories: &'static [&'static str],
    pub links: &'static [ProjectLink],
    pub icon: ProjectIcon,
    pub images: &'static [&'static str],
    pub details: ProjectDetails,
}

pub struct CategoryDef {
    pub id: &'static str,
    pub label: &'static str,
}

pub const CATEGORIES: &[CategoryDef] = &[
    CategoryDef { id: "All", label: "All Projects" },
    CategoryDef { id: "Machine Learning", label: "Machine Learning & CV" },
    CategoryDef { id: "IoT", label: "IoT & Telemetry" },
    CategoryDef { id: "Data Science", label: "Data Science & GIS" },
    CategoryDef { id: "Web Dev", label: "Web & Enterprise" },
];

pub const PROJECTS_DATA: &[Project] = &[
    Project {
        id: 1,
        slug: "aquavion",
        title: "Aquavion",
        role: "Systems Lead & IoT Firmware Engineer",
        desc: "Industrial-grade IoT freshwater catfish aquaculture telemetry platform integrating submerged ESP32 sensor probes, automated non-linear calibration offsets, and a Next.js real-time analytics dashboard.",
        tech: &["Next.js", "Firebase", "ESP32", "Arduino", "C++", "IoT"],
        categories: &["IoT", "Web Dev"],
        links: &[
            ProjectLink { link_type: "iot", label: "IoT Firmware", url: "https://github.com/VarizkyNaldiba/Smart_Aqua_IOT" },
            ProjectLink { link_type: "web", label: "Live Dashboard", url: "https://aqua-vion.vercel.app/" },
            ProjectLink { link_type: "progress", label: "Technical Roadmap", url: "https://dashboard-notion-aqua-vion.vercel.app/" },
        ],
        icon: ProjectIcon::Droplet,
        images: &[
            "/assets/projects/01-aquavion/aquavion-dashboard-live.png",
            "/assets/projects/01-aquavion/dashboardAqua-vion.png",
            "/assets/projects/01-aquavion/iot-AquaVion.jpeg",
        ],
        details: ProjectDetails {
            overview: "Aquavion is an end-to-end telemetry and monitoring system designed to optimize freshwater catfish (lele) aquaculture. It continuously monitors critical water parameters—including pH, temperature, and turbidity—transmitting telemetry to a Firebase Realtime Database and alerting operators via a Next.js web application to prevent toxic water conditions and harvest losses.",
            features: &[
                "Continuous multi-sensor telemetry (analog pH, DS18B20 temperature, nephelometric turbidity)",
                "Microcontroller firmware calibrated with custom non-linear sensor offset curves and temperature compensation",
                "Non-volatile circular flash buffer on ESP32 ensuring zero data loss during agricultural network downtime",
                "Interactive Next.js analytics dashboard with threshold-based visual alerts and telemetry trends synchronized via Firebase",
            ],
            challenges: "Sensor probe calibration drift under constant underwater exposure, coupled with intermittent agricultural WiFi connections causing erratic data loss.",
            solution: "Engineered firmware-level polynomial calibration offset curves and a non-volatile local circular buffer on the ESP32 that caches telemetry readings and auto-synchronizes upon reconnection.",
        },
    },
    Project {
        id: 2,
        slug: "catfishcare-tfs2026",
        title: "CatfishCare — Automated Aquaculture Care System",
        role: "Lead Systems Architect & Competitor",
        desc: "Award-winning IoT ecosystem for catfish farm monitoring and automated care, recognized as 5th Place (Consolation Prize 2) at the National Scientific Writing Competition Techno Fair and Seminar (TFS) 2026.",
        tech: &["ESP32", "C++", "IoT Telemetry", "Automated Care", "Sensors"],
        categories: &["IoT", "Hardware & Systems"],
        links: &[
            ProjectLink { link_type: "repo", label: "IoT Firmware Repo", url: "https://github.com/VarizkyNaldiba/Smart_Aqua_IOT" },
            ProjectLink { link_type: "web", label: "Live Dashboard", url: "https://aqua-vion.vercel.app/" },
        ],
        icon: ProjectIcon::Trophy,
        images: &[
            "/assets/projects/02-catfishcare-tfs2026/piala-juara-harapan-2.jpg",
            "/assets/projects/02-catfishcare-tfs2026/sertifikat-tfs-2026.jpg",
            "/assets/projects/02-catfishcare-tfs2026/1-salinan-img_4717.jpg",
            "/assets/projects/02-catfishcare-tfs2026/2-salinan-img_4729.jpg",
            "/assets/projects/02-catfishcare-tfs2026/3-salinan-img_4862.jpg",
            "/assets/projects/02-catfishcare-tfs2026/4-salinan-img_4990.jpg",
        ],
        details: ProjectDetails {
            overview: "Formulated for the National Scientific Writing Competition Techno Fair and Seminar (TFS) 2026 at Politeknik Negeri Malang under the theme 'Empowering Indonesia's Digital Sovereignty'. CatfishCare introduces an autonomous framework bridging IoT sensing directly to actionable physical pond interventions.",
            features: &[
                "Awarded 5th Place (Consolation Prize 2) at National Level LKTI Techno Fair and Seminar (TFS) 2026 (SK No. 27881/PL2.3/KM/2026)",
                "Real-time continuous water quality monitoring (pH, temperature, turbidity, water level)",
                "Automated water exchange actuation mechanism triggered when water parameters breach safety thresholds",
                "Actionable architecture framework: DATA (Sensors) -> INTELLIGENCE (Analytics & Prediction) -> ACTION (Automated Care)",
            ],
            challenges: "Synchronizing high-load physical actuator triggers (water pumps and solenoids) without causing electrical noise interference on sensitive analog probe readings.",
            solution: "Designed optocoupler galvanic isolation relays between ESP32 control logic and inductive pump loads, paired with moving-window software debounce algorithms.",
        },
    },
    Project {
        id: 4,
        slug: "simojang-brin-webgis",
        title: "SIMOJANG Brantas (Riset BRIN x Polinema)",
        role: "IT & WebGIS Production Developer",
        desc: "Participatory WebGIS spatial information and early warning platform for flood monitoring in the Upper Brantas River Basin, developed under institutional research collaboration with BRIN.",
        tech: &["WebGIS", "Leaflet", "OpenStreetMap", "BMKG Telemetry", "BPBD Inundation Data", "Spatial DB"],
        categories: &["Web Dev", "Data Science", "Data Analyst"],
        links: &[
            ProjectLink { link_type: "web", label: "Live Production WebGIS", url: "https://simojang.let.polinema.ac.id/" },
            ProjectLink { link_type: "doc", label: "Official Research Certificate (PDF)", url: "/assets/projects/04-simojang-brin-webgis/16.%20Varizky%20Naldiba%20Rimra_sign.pdf" },
        ],
        icon: ProjectIcon::Map,
        images: &[
            "/assets/projects/04-simojang-brin-webgis/sertifikat-riset-brin-polinema.png",
            "/assets/projects/04-simojang-brin-webgis/simojang-live-map.png",
            "/assets/projects/04-simojang-brin-webgis/simojang-web-production.png",
            "/assets/projects/04-simojang-brin-webgis/diskusi-riset-brin.jpg",
            "/assets/projects/04-simojang-brin-webgis/img-20260518-wa0020.jpg",
            "/assets/projects/04-simojang-brin-webgis/img-20260519-wa0055.jpg",
            "/assets/projects/04-simojang-brin-webgis/img-20260521-wa0027.jpg",
            "/assets/projects/04-simojang-brin-webgis/dokumen-riset-brin-1.png",
            "/assets/projects/04-simojang-brin-webgis/dokumen-riset-brin-2.png",
        ],
        details: ProjectDetails {
            overview: "Developed as part of applied research (Riset Terapan Inovasi DIPA Polinema in collaboration with Badan Riset dan Inovasi Nasional / BRIN). SIMOJANG Brantas establishes a collaborative, location-based early warning system consolidating hydrometeorological radar data and municipal emergency records.",
            features: &[
                "Production-deployed WebGIS platform accessible publicly at simojang.let.polinema.ac.id",
                "Real-time precipitation layer integration with BMKG radar reflectivity bands (very light to extreme rainfall)",
                "Municipal BPBD secondary flood reporting with georeferenced affected household counts (<10, 10-100, >100 households)",
                "Elevation contours and participatory crowdsourced flood hazard submission portal for local communities",
            ],
            challenges: "Rendering dense vector boundaries and high-frequency live spatial weather updates smoothly on lightweight client browsers without frame drops.",
            solution: "Structured dynamic GeoJSON feature layers with Leaflet canvas rendering and coordinate precision pruning, backed by optimized server-side query endpoints.",
        },
    },
    Project {
        id: 5,
        slug: "algasense",
        title: "AlgaSense: Marine Seaweed IoT & ML (TFS 2025)",
        role: "Machine Learning & Embedded Systems Engineer",
        desc: "Intelligent subsea marine telemetry and predictive deep learning system monitoring seaweed aquaculture in Sumenep, Madura, awarded National Finalist at Techno Fair and Seminar (TFS) 2025.",
        tech: &["Python", "TensorFlow", "Keras", "LSTM", "Google Colab", "ESP32", "Salinity & DO Sensors"],
        categories: &["IoT", "Machine Learning"],
        links: &[
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/Algasense" },
            ProjectLink { link_type: "colab", label: "Colab Notebook", url: "https://colab.research.google.com/drive/188LKZtiXvQ8Q-nwy9ZtR2h_-UmRNYp_3" },
        ],
        icon: ProjectIcon::Droplet,
        images: &[
            "/assets/projects/05-algasense/tim-algasense-banner.jpg",
            "/assets/projects/05-algasense/panggung-tfs-2025.jpg",
            "/assets/projects/05-algasense/sertifikat-tfs2025-finalist.png",
        ],
        details: ProjectDetails {
            overview: "Developed as a scientific innovation for the National Scientific Writing Competition Techno Fair and Seminar (TFS) 2025 at Politeknik Negeri Malang (Sertifikat No. 16002/PL2.3/KM/2025). It pairs subsea IoT sensing (salinity, pH, temperature, dissolved oxygen) with recurrent deep learning to safeguard marine seaweed cultivators in Sumenep.",
            features: &[
                "National Finalist at the National Scientific Paper Competition Techno Fair and Seminar (TFS) 2025 (UKM Pendidikan dan Penalaran Polinema)",
                "Continuous oceanic telemetry acquisition capturing ambient salinity, pH, temperature, and dissolved oxygen",
                "Long Short-Term Memory (LSTM) recurrent neural network architecture forecasting seaweed growth trajectories",
                "Actionable harvest maturity index protecting cultivators from unexpected environmental salinity drops",
            ],
            challenges: "High-frequency sensor telemetry noise caused by tidal turbulence and limited historical oceanic time-series samples.",
            solution: "Applied moving-average temporal smoothing algorithms and implemented recurrent dropout regularization within LSTM memory cells to prevent overfitting on seasonal anomalies.",
        },
    },
    Project {
        id: 7,
        slug: "agroclimatology-intelecta",
        title: "Agroclimatology Weather Prediction (Intelecta Cup)",
        role: "ML Engineer & Data Scientist (Team P-1 ML)",
        desc: "Competitive time-series climate regression pipeline achieving Rank 18 out of 82 national teams with a Kaggle score of 94.310 at the INTELECTA CUP 2025 Data Mining Competition.",
        tech: &["Python", "CatBoost", "XGBoost", "Scikit-Learn", "Pandas", "Feature Engineering"],
        categories: &["Machine Learning", "Data Science"],
        links: &[
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/Intelecta_P-1ML" },
        ],
        icon: ProjectIcon::Thermometer,
        images: &[
            "/assets/projects/07-agroclimatology-intelecta/leaderboard-rank18.jpg",
            "/assets/projects/07-agroclimatology-intelecta/sertifikat-peserta-intelecta.png",
            "/assets/projects/07-agroclimatology-intelecta/sesi-coding-lab.jpg",
            "/assets/projects/07-agroclimatology-intelecta/intelecta-team-lab4.jpg",
        ],
        details: ProjectDetails {
            overview: "Built for the INTELECTA CUP 2025 Data Mining Competition by team P-1 ML from Politeknik Negeri Malang. Serving as ML Engineer, handled end-to-end data preprocessing, model exploration across boosting algorithms, and final submission formulation—achieving 18th place among 82 national university teams.",
            features: &[
                "Achieved 18th place out of 82 participants on the official Kaggle Scoreboard with an accuracy index of 94.310",
                "Optimized regression pipeline utilizing CatBoost and XGBoost ensemble algorithms",
                "Extensive meteorological feature engineering including multi-period rolling statistics and cyclical transformations",
                "Rigorous cross-validation mitigating overfitting on localized East Java climatic anomalies",
            ],
            challenges: "Handling high multi-collinearity between ambient temperature, humidity, and barometric pressure under sudden seasonal weather anomalies.",
            solution: "Engineered harmonic sine/cosine seasonal date encodings combined with feature attribution importance thresholds, elevating predictive score to 94.310.",
        },
    },
    Project {
        id: 8,
        slug: "slb-spatial-disparity",
        title: "SLB Spatial Disparity Analysis (Jatim Datathon 2025)",
        role: "Lead Geospatial Data Analyst (Team Tim Maju Lancar)",
        desc: "Geodemographic spatial accessibility analysis evaluating infrastructure equity across 38 East Java regencies for Special Education Schools (SLB) at Jatim Datathon 2025.",
        tech: &["Python", "Pandas", "Matplotlib", "GeoJSON", "Folium", "HuggingFace"],
        categories: &["Data Science", "Data Analyst"],
        links: &[
            ProjectLink { link_type: "web", label: "Interactive GIS Dashboard", url: "https://huggingface.co/spaces/Tim-Maju-Lancar-Datathon/Dashboard-Tim-Maju-Lancar-Datathon-Jatim-2025" },
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/FarrelAD/Tim-Maju-Lancar-Datathon-Jatim-2025" },
        ],
        icon: ProjectIcon::GraduationCap,
        images: &[
            "/assets/projects/08-slb-spatial-disparity/datathon1.png",
            "/assets/projects/08-slb-spatial-disparity/datathon-documentation-1.jpg",
            "/assets/projects/08-slb-spatial-disparity/datathon-documentation-2.jpg",
            "/assets/projects/08-slb-spatial-disparity/sertifikat-peserta-datathon.png",
        ],
        details: ProjectDetails {
            overview: "An analytical study developed for Datathon Jatim 2025 ('Shaping The Future with Open Data') by team Tim Maju Lancar (Politeknik Negeri Malang). The project investigated the spatial distribution of special education facilities across East Java, producing a data-driven gap index to highlight underserved municipalities and assist public resource allocation.",
            features: &[
                "Official Participant in Jatim Datathon 2025 ('Shaping The Future with Open Data') by Diskominfo Provinsi Jawa Timur",
                "Achieved 22nd National Rank with an official score of 83.85 on the Jatim Datathon 2025 Leaderboard",
                "Demographic and municipal data harmonization across 38 administrative regencies and cities in East Java",
                "Spatial Accessibility Index (SAI) formulation correlating special education capacity with regional youth disability statistics",
                "Interactive web GIS dashboard with choropleth heatmaps deployed to HuggingFace Spaces",
            ],
            challenges: "Reconciling disparate municipal registries with inconsistent administrative naming conventions, missing coordinates, and incompatible spatial boundaries.",
            solution: "Engineered an automated Python ETL pipeline leveraging Levenshtein fuzzy string matching to standardize location metadata and bind attributes directly to GeoJSON polygon geometries.",
        },
    },
    Project {
        id: 6,
        slug: "crowd-density-hology",
        title: "Crowd Density Estimation (Hology 8.0)",
        role: "Deep Learning & Computer Vision Engineer (Team Penyelam Handal)",
        desc: "Deep convolutional density map regression system estimating crowd counts in unconstrained surveillance imagery developed for Hology 8.0 Data Mining Competition.",
        tech: &["Python", "TensorFlow", "PyTorch", "MCNN", "CSRNet", "OpenCV"],
        categories: &["Machine Learning", "Data Science"],
        links: &[
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/PenyelamHandal_Hology" },
        ],
        icon: ProjectIcon::Users,
        images: &[
            "/assets/projects/06-crowd-density-hology/hology-density-model.png",
            "/assets/projects/06-crowd-density-hology/hology-team-lab1.jpg",
            "/assets/projects/06-crowd-density-hology/hology-team-lab2.jpg",
        ],
        details: ProjectDetails {
            overview: "Developed for the Hology 8.0 Data Mining competition by team Penyelam Handal. The goal was to accurately predict the number of individuals in high-density scenes characterized by severe perspective distortion, partial body occlusions, and variable lighting.",
            features: &[
                "Official Participant at Hology 8.0 Data Mining Competition with team Penyelam Handal",
                "Deep density map regression architecture implementing Multi-Column Convolutional Neural Networks (MCNN)",
                "Trained on a benchmark dataset of 1,900 dense images with rigorous multi-scale data augmentations",
                "Model convergence validated across 500 benchmark test images using Mean Absolute Error (MAE) and Mean Squared Error (MSE)",
            ],
            challenges: "Exponential scale variance of human heads caused by extreme camera perspective angles and heavy multi-body occlusion.",
            solution: "Designed multi-branch convolutional pathways with disparate kernel sizes (3x3, 5x5, 7x7) to extract scale-invariant density features before density map reconstruction.",
        },
    },
    Project {
        id: 9,
        slug: "ai-restaurant-advisory",
        title: "AI Restaurant Advisory System",
        role: "Applied AI & Data Scientist",
        desc: "Generative AI decision-support platform for food service enterprises (RM Padang) powered by Google Gemini API and Streamlit, synthesizing financial margins, ingredient seasonality, and BCG menu matrices.",
        tech: &["Python", "Google Gemini API", "Streamlit", "Prompt Engineering", "Pandas"],
        categories: &["Data Science", "Machine Learning"],
        links: &[
            ProjectLink { link_type: "web", label: "Live Streamlit App", url: "https://varizkynaldiba-project-of-llm-based-tools-and-gem-fnb-rm-vjbmhr.streamlit.app/" },
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/Project-of-LLM-Based-Tools-and-Gemini-API-Integration-for-Data-Scientists" },
        ],
        icon: ProjectIcon::Bot,
        images: &[
            "/assets/projects/09-ai-restaurant-advisory/fnb-consultant-live.png",
            "/assets/projects/09-ai-restaurant-advisory/rmpadang.png",
        ],
        details: ProjectDetails {
            overview: "An AI business advisory tool designed for traditional and independent food service operators (such as RM Padang). Grounded in practical commercial culinary operations, the application analyzes menu item margins, seasonal ingredient price swings, and customer reviews to provide actionable culinary optimizations and portion cost controls.",
            features: &[
                "Contextual domain reasoning powered by Google Gemini API with strict system prompt schemas",
                "Interactive Streamlit analytical interface tailored for independent and multi-outlet F&B operators",
                "Menu engineering BCG matrix automating profitability vs popularity categorization",
                "Automated recipe costing audits and dynamic inventory replenishment recommendations",
            ],
            challenges: "Eliminating generative hallucination and standardizing localized culinary cost indices and ingredient perishability curves.",
            solution: "Developed structured prompt engineering templates with schema-validated context injection, enforcing deterministic calculations for margins, supplier cost shifts, and shelf-life metrics.",
        },
    },
    Project {
        id: 10,
        slug: "fruit-classification",
        title: "Fruit Classification Computer Vision",
        role: "Computer Vision & ML Engineer",
        desc: "Production-ready image classification pipeline recognizing 16 fruit varieties using hybrid feature extraction (GLCM, Wavelet, HOG) coupled with hyperparameter-tuned Support Vector Machines.",
        tech: &["Python", "OpenCV", "Scikit-Learn", "GLCM", "Wavelet", "HOG", "SVM", "HuggingFace"],
        categories: &["Machine Learning", "Data Science"],
        links: &[
            ProjectLink { link_type: "web", label: "HuggingFace Space", url: "https://huggingface.co/spaces/Zelectra/PBL.MachineLearningAndPCVK" },
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/PBL_SMT_5" },
        ],
        icon: ProjectIcon::Camera,
        images: &[
            "/assets/projects/10-fruit-classification/fruit-classifier-live.jpg",
            "/assets/projects/10-fruit-classification/fruitdetection.png",
        ],
        details: ProjectDetails {
            overview: "A Project-Based Learning research system exploring feature engineering for multi-class visual recognition. By extracting spatial texture descriptors, wavelet frequency distributions, and gradient orientations, the system achieves robust 16-category fruit classification using Support Vector Machines without requiring massive compute budgets.",
            features: &[
                "Multi-scale feature extraction combining GLCM texture matrices, 2D Discrete Wavelet Transform, and HOG edge descriptors",
                "Multi-class Support Vector Machine (SVM) classifier optimized with Radial Basis Function (RBF) kernel tuning",
                "Production inference service hosted on HuggingFace Spaces with client-side image uploads and sub-second classification",
                "Real-time prediction confidence vector and probability breakdown across all 16 target classes",
            ],
            challenges: "High intraclass variability, uneven illumination gradients, and subtle boundary textures among similar botanical classes.",
            solution: "Implemented Contrast Limited Adaptive Histogram Equalization (CLAHE) with morphological foreground masks to produce an illumination-invariant composite feature representation.",
        },
    },
    Project {
        id: 3,
        slug: "pkm-gft-sais",
        title: "Smart Aquaculture Intelligence System (SAIS)",
        role: "Principal Author & System Conceptor",
        desc: "Nationally funded conceptual blueprint (Selected for Phase 2 National Research Grant Polinema 2026) designing an AI-driven, distributed aquaculture management framework for freshwater fish food self-sufficiency.",
        tech: &["AI Systems", "Digital Twin", "Autonomous Smart Farm", "IoT Telemetry", "National Policy Modeling"],
        categories: &["Research & AI", "IoT"],
        links: &[
            ProjectLink { link_type: "doc", label: "Official Award Letter (SK PKM 2026)", url: "#" },
        ],
        icon: ProjectIcon::FileText,
        images: &[
            "/assets/projects/03-pkm-gft-sais/proposal-sais-pkm-gft.png",
            "/assets/projects/03-pkm-gft-sais/sk-lolos-tahap2-pkm.png",
        ],
        details: ProjectDetails {
            overview: "Written as an official PKM-GFT proposal at Politeknik Negeri Malang and successfully selected under the Phase 2 Incentive Scheme (Letter No: 40/WADIR.III/KM/2026). The paper outlines the SAIS 2045 blueprint to transform traditional fragmented aquaculture into a unified data-backed national infrastructure.",
            features: &[
                "Official selection in PKM POLINEMA 2026 Phase 2 Incentive Scheme under the authorship of Varizky Naldiba Rimra",
                "SAIS 2045 architectural layer unifying sensing nodes, edge compute, and national regulatory dashboards",
                "Autonomous Smart Farm algorithmic flowchart coordinating closed-loop feeding, aeration, and bio-floc monitoring",
                "Digital Twin simulation layer modeling microclimate fluctuations against catfish mortality rates",
            ],
            challenges: "Synthesizing macro-level socio-economic fishery statistics across East Java with micro-level edge sensor realities into a single coherent governance framework.",
            solution: "Engineered a tiered hierarchy separating edge hardware loops (instant survival triggers) from cloud analytical tiers (regional supply chain and harvest forecasting).",
        },
    },
    Project {
        id: 11,
        slug: "simpres",
        title: "SIMPRES: Student Achievement Management System",
        role: "Full-Stack Systems Engineer",
        desc: "Enterprise academic portal for the Information Technology Department at Politeknik Negeri Malang, streamlining student competition verification and integrating PROMETHEE Decision Support System (DSS) matching.",
        tech: &["Laravel", "PHP", "MySQL", "PROMETHEE DSS", "Bootstrap", "RBAC"],
        categories: &["Web Dev"],
        links: &[
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/Prestasi-Mahasiswa-S4" },
        ],
        icon: ProjectIcon::Trophy,
        images: &[
            "/assets/projects/11-simpres/dashboard-simpres.jpg",
            "/assets/projects/11-simpres/hasil-promethee.jpg",
            "/assets/projects/11-simpres/penilaian.jpg",
        ],
        details: ProjectDetails {
            overview: "Developed as the 4th-semester Project-Based Learning capstone for the Information Technology Department at Politeknik Negeri Malang. It unifies the submission, advisory, and verification workflows for student academic and non-academic competition achievements.",
            features: &[
                "Role-based access control (RBAC) supporting Students, Faculty Mentors, and Department Administrators",
                "Comprehensive Faculty portal for reviewing achievement evidence, audit trails, and official competition recommendations",
                "PROMETHEE II Decision Support System algorithm matching verified student competencies to national and international contests",
                "Automated generation of departmental accomplishment transcripts and student achievement portfolios",
            ],
            challenges: "Architecting relational database integrity across multi-tiered approval chains during high-volume end-of-semester certification deadlines.",
            solution: "Designed normalized MySQL schemas with transactional ACID guarantees, database indexing on approval state machines, and authenticated document storage.",
        },
    },
    Project {
        id: 12,
        slug: "tata-tertib-mahasiswa",
        title: "Sistem Tata Tertib Mahasiswa",
        role: "UI/UX & Frontend Systems Developer",
        desc: "Institutional compliance and disciplinary management platform developed for Politeknik Negeri Malang to digitize code-of-conduct enforcement, transparent penalty logging, and student appeals.",
        tech: &["Figma", "Laravel", "Bootstrap", "UI/UX Design"],
        categories: &["Web Dev"],
        links: &[
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/TataTertibMhs" },
        ],
        icon: ProjectIcon::ShieldAlert,
        images: &[
            "/assets/projects/12-tata-tertib-mahasiswa/ui-tatib-full.png",
        ],
        details: ProjectDetails {
            overview: "A 3rd-semester Project-Based Learning initiative modernizing how student conduct and institutional policies are tracked at Politeknik Negeri Malang. It replaced paper notices with an accessible, transparent digital workflow.",
            features: &[
                "End-to-end Figma UI/UX design architecture, design system tokens, and interactive user journeys",
                "Student compliance dashboard providing real-time visibility into conduct standings, violation thresholds, and policy references",
                "Administrative departmental console for structured violation logging, photo evidence attachment, and sanction assignment",
                "Transparent grievance and dispute resolution workflow for student affairs officers",
            ],
            challenges: "Balancing administrative policy rigor with transparent, constructive user flows to prevent adversarial student experiences.",
            solution: "Conducted stakeholder alignment sessions with campus administration and student council leaders, implementing an objective, state-driven status hierarchy.",
        },
    },
    Project {
        id: 13,
        slug: "school-spatial-gis",
        title: "School Spatial Distribution GIS",
        role: "Spatial Data Analyst",
        desc: "Geographic Information System (GIS) analytics project investigating the spatial clustering, regional density, and accessibility radii of secondary schools across East Java.",
        tech: &["Python", "GeoJSON", "Folium", "GIS", "Pandas", "K-Means"],
        categories: &["Data Science", "Data Analyst"],
        links: &[
            ProjectLink { link_type: "repo", label: "Source Code", url: "https://github.com/VarizkyNaldiba/SchoolSpatial_on_EastJava" },
        ],
        icon: ProjectIcon::Map,
        images: &[
            "/assets/projects/13-school-spatial-gis/peta-sebaran-total.png",
            "/assets/projects/13-school-spatial-gis/distribusi-sekolah.png",
            "/assets/projects/13-school-spatial-gis/komparasi-sekolah.png",
        ],
        details: ProjectDetails {
            overview: "A spatial data analytics project investigating the geographic concentration and gaps in educational infrastructure across East Java. The analysis highlights accessibility challenges between urban education centers and remote rural districts.",
            features: &[
                "Geospatial vector analysis rendering academic facilities over regional polygon boundaries using Folium and GeoJSON",
                "Spatial point pattern analysis and K-Means clustering identifying educational saturation hubs versus underserved rural areas",
                "Euclidean and network distance matrices computing accessibility buffers from peripheral settlements to secondary institutions",
            ],
            challenges: "Browser memory exhaustion and frame rate degradation when rendering thousands of geospatial coordinate markers simultaneously.",
            solution: "Implemented hierarchical marker clustering algorithms in Folium and reduced coordinate precision in GeoJSON topology, yielding a 65% decrease in client rendering overhead.",
        },
    },
];

pub fn filter_projects(category: &str) -> Vec<&'static Project> {
    if category == "All" {
        PROJECTS_DATA.iter().collect()
    } else {
        let needle = category.to_lowercase();
        PROJECTS_DATA
            .iter()
            .filter(|p| p.categories.iter().any(|c| c.to_lowercase().contains(&needle)))
            .collect()
    }
}

pub fn get_short_project_title(proj: &Project) -> String {
    match proj.slug {
        "catfishcare-tfs2026" => "CatfishCare".to_string(),
        "simojang-brin-webgis" => "SIMOJANG Brantas".to_string(),
        "algasense" => "AlgaSense".to_string(),
        "pkm-gft-sais" => "SAIS Aquaculture".to_string(),
        "crowd-density-hology" => "Crowd Density".to_string(),
        "agroclimatology-intelecta" => "Agroclimatology".to_string(),
        "slb-spatial-disparity" => "SLB Spatial Disparity".to_string(),
        "ai-restaurant-advisory" => "AI Restaurant Advisory".to_string(),
        "fruit-classification" => "Fruit Classification".to_string(),
        "simpres" => "SIMPRES".to_string(),
        "tata-tertib-mahasiswa" => "SIM Tatib Mahasiswa".to_string(),
        "school-spatial-gis" => "School Spatial GIS".to_string(),
        "aquavion" => "Aquavion".to_string(),
        _ => proj
            .title
            .split('—')
            .next()
            .unwrap_or(proj.title)
            .split(':')
            .next()
            .unwrap_or(proj.title)
            .trim()
            .to_string(),
    }
}

pub fn get_project_honor(slug: &str) -> Option<&'static str> {
    match slug {
        "catfishcare-tfs2026" => Some("National 5th Place LKTI Techno Fair and Seminar (TFS) 2026"),
        "pkm-gft-sais" => Some("PKM-GFT 2026 Phase 2 Research Grant"),
        "simojang-brin-webgis" => Some("Applied Research Collaboration BRIN × Polinema"),
        "algasense" => Some("National Finalist LKTI Techno Fair and Seminar (TFS) 2025"),
        "agroclimatology-intelecta" => Some("Rank 18/82 Intelecta Cup 2025"),
        "slb-spatial-disparity" => Some("Selected Competitor Jatim Datathon 2025"),
        "crowd-density-hology" => Some("Selected Competitor Hology 8.0"),
        _ => None,
    }
}

pub fn get_honor_badge_class(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    if lower.contains("juara") || lower.contains("5th place") || lower.contains("winner") {
        "honor-juara"
    } else if lower.contains("finalis") || lower.contains("finalist") {
        "honor-finalist"
    } else if lower.contains("peserta") || lower.contains("selected") || lower.contains("competitor") {
        "honor-peserta"
    } else {
        "honor-general"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_count_is_13_with_unique_ids_and_slugs() {
        assert_eq!(PROJECTS_DATA.len(), 13);
        let mut ids = std::collections::HashSet::new();
        let mut slugs = std::collections::HashSet::new();
        for p in PROJECTS_DATA {
            assert!(ids.insert(p.id), "Duplicate project id: {}", p.id);
            assert!(slugs.insert(p.slug), "Duplicate project slug: {}", p.slug);
            assert!(!p.images.is_empty(), "Project {} missing images", p.slug);
        }
    }

    #[test]
    fn category_filtering_matches_expected_counts() {
        assert_eq!(filter_projects("All").len(), 13);
        assert_eq!(filter_projects("Machine Learning").len(), 5);
        assert_eq!(filter_projects("IoT").len(), 4);
        assert_eq!(filter_projects("Data Science").len(), 7);
        assert_eq!(filter_projects("Web Dev").len(), 4);
    }

    #[test]
    fn honor_badge_classification_works() {
        let honor = get_project_honor("catfishcare-tfs2026").unwrap();
        assert_eq!(get_honor_badge_class(honor), "honor-juara");
        assert_eq!(
            get_honor_badge_class(get_project_honor("algasense").unwrap()),
            "honor-finalist"
        );
        assert_eq!(
            get_honor_badge_class(get_project_honor("crowd-density-hology").unwrap()),
            "honor-peserta"
        );
        assert!(get_project_honor("aquavion").is_none());
    }
}
