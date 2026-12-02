use leptos::prelude::*;

use crate::data::projects::ProjectIcon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    ArrowRight,
    ArrowUpRight,
    ArrowUp,
    Mail,
    FileText,
    BookOpen,
    Trophy,
    Briefcase,
    Calendar,
    Building2,
    MapPin,
    GraduationCap,
    Brain,
    Cpu,
    Database,
    Globe,
    Wrench,
    Server,
    Copy,
    ExternalLink,
    Clock,
    CheckCircle2,
    Sparkles,
    ChevronLeft,
    ChevronRight,
    X,
    CheckCircle,
    Maximize2,
    Check,
    Image,
    Droplet,
    Map,
    Users,
    Thermometer,
    Bot,
    Camera,
    ShieldAlert,
    // Brand icons
    Github,
    Linkedin,
    Instagram,
    TikTok,
    Bilibili,
    Facebook,
    GoogleColab,
    HuggingFace,
    Kaggle,
}

impl From<ProjectIcon> for IconKind {
    fn from(icon: ProjectIcon) -> Self {
        match icon {
            ProjectIcon::Droplet => IconKind::Droplet,
            ProjectIcon::Trophy => IconKind::Trophy,
            ProjectIcon::FileText => IconKind::FileText,
            ProjectIcon::Map => IconKind::Map,
            ProjectIcon::Users => IconKind::Users,
            ProjectIcon::Thermometer => IconKind::Thermometer,
            ProjectIcon::GraduationCap => IconKind::GraduationCap,
            ProjectIcon::Bot => IconKind::Bot,
            ProjectIcon::Camera => IconKind::Camera,
            ProjectIcon::ShieldAlert => IconKind::ShieldAlert,
        }
    }
}

#[component]
pub fn SvgIcon(
    kind: IconKind,
    #[prop(default = 16)] size: u32,
    #[prop(optional)] color: Option<&'static str>,
    #[prop(optional)] class: Option<&'static str>,
    #[prop(optional)] style: Option<&'static str>,
    #[prop(default = "2")] stroke_width: &'static str,
) -> impl IntoView {
    let is_brand = matches!(
        kind,
        IconKind::Github
            | IconKind::Linkedin
            | IconKind::Instagram
            | IconKind::TikTok
            | IconKind::Bilibili
            | IconKind::Facebook
            | IconKind::GoogleColab
            | IconKind::HuggingFace
            | IconKind::Kaggle
    );

    let fill_attr = if is_brand { "currentColor" } else { "none" };
    let stroke_attr = if is_brand {
        "none"
    } else {
        color.unwrap_or("currentColor")
    };
    let size_str = size.to_string();
    let class_attr = class.unwrap_or("");
    let style_attr = style.unwrap_or("");

    let inner = match kind {
        IconKind::ArrowRight => view! {
            <path d="M5 12h14" /><path d="m12 5 7 7-7 7" />
        }.into_any(),
        IconKind::ArrowUpRight => view! {
            <path d="M7 7h10v10" /><path d="M7 17 17 7" />
        }.into_any(),
        IconKind::ArrowUp => view! {
            <path d="m5 12 7-7 7 7" /><path d="M12 19V5" />
        }.into_any(),
        IconKind::Mail => view! {
            <rect width="20" height="16" x="2" y="4" rx="2" />
            <path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" />
        }.into_any(),
        IconKind::FileText => view! {
            <path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" />
            <path d="M14 2v4a2 2 0 0 0 2 2h4" />
            <path d="M10 9H8" /><path d="M16 13H8" /><path d="M16 17H8" />
        }.into_any(),
        IconKind::BookOpen => view! {
            <path d="M12 7v14" />
            <path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z" />
        }.into_any(),
        IconKind::Trophy => view! {
            <path d="M6 9H4.5a2.5 2.5 0 0 1 0-5H6" />
            <path d="M18 9h1.5a2.5 2.5 0 0 0 0-5H18" />
            <path d="M4 22h16" />
            <path d="M10 14.66V17c0 .55-.47.98-.97 1.21C7.85 18.75 7 20.24 7 22" />
            <path d="M14 14.66V17c0 .55.47.98.97 1.21C16.15 18.75 17 20.24 17 22" />
            <path d="M18 2H6v7a6 6 0 0 0 12 0V2Z" />
        }.into_any(),
        IconKind::Briefcase => view! {
            <path d="M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16" />
            <rect width="20" height="14" x="2" y="6" rx="2" />
        }.into_any(),
        IconKind::Calendar => view! {
            <path d="M8 2v4" /><path d="M16 2v4" />
            <rect width="18" height="18" x="3" y="4" rx="2" />
            <path d="M3 10h18" />
        }.into_any(),
        IconKind::Building2 => view! {
            <path d="M6 22V4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v18Z" />
            <path d="M6 12H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h2" />
            <path d="M18 9h2a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-2" />
            <path d="M10 6h4" /><path d="M10 10h4" /><path d="M10 14h4" /><path d="M10 18h4" />
        }.into_any(),
        IconKind::MapPin => view! {
            <path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0" />
            <circle cx="12" cy="10" r="3" />
        }.into_any(),
        IconKind::GraduationCap => view! {
            <path d="M21.42 10.922a1 1 0 0 0-.019-1.838L12.83 5.18a2 2 0 0 0-1.66 0L2.6 9.08a1 1 0 0 0 0 1.832l8.57 3.908a2 2 0 0 0 1.66 0z" />
            <path d="M22 10v6" />
            <path d="M6 12.5V16a6 3 0 0 0 12 0v-3.5" />
        }.into_any(),
        IconKind::Brain => view! {
            <path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z" />
            <path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z" />
            <path d="M15 13a4.5 4.5 0 0 1-3-4 4.5 4.5 0 0 1-3 4" />
        }.into_any(),
        IconKind::Cpu => view! {
            <rect width="16" height="16" x="4" y="4" rx="2" />
            <rect width="6" height="6" x="9" y="9" rx="1" />
            <path d="M15 2v2" /><path d="M15 20v2" /><path d="M2 15h2" /><path d="M2 9h2" />
            <path d="M20 15h2" /><path d="M20 9h2" /><path d="M9 2v2" /><path d="M9 20v2" />
        }.into_any(),
        IconKind::Database => view! {
            <ellipse cx="12" cy="5" rx="9" ry="3" />
            <path d="M3 5V19A9 3 0 0 0 21 19V5" />
            <path d="M3 12A9 3 0 0 0 21 12" />
        }.into_any(),
        IconKind::Globe => view! {
            <circle cx="12" cy="12" r="10" />
            <path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" />
            <path d="M2 12h20" />
        }.into_any(),
        IconKind::Wrench => view! {
            <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z" />
        }.into_any(),
        IconKind::Server => view! {
            <rect width="20" height="8" x="2" y="2" rx="2" ry="2" />
            <rect width="20" height="8" x="2" y="14" rx="2" ry="2" />
            <line x1="6" x2="6.01" y1="6" y2="6" />
            <line x1="6" x2="6.01" y1="18" y2="18" />
        }.into_any(),
        IconKind::Copy => view! {
            <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
            <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
        }.into_any(),
        IconKind::ExternalLink => view! {
            <path d="M15 3h6v6" /><path d="M10 14 21 3" />
            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
        }.into_any(),
        IconKind::Clock => view! {
            <circle cx="12" cy="12" r="10" /><polyline points="12 6 12 12 16 14" />
        }.into_any(),
        IconKind::CheckCircle2 | IconKind::CheckCircle => view! {
            <circle cx="12" cy="12" r="10" /><path d="m9 12 2 2 4-4" />
        }.into_any(),
        IconKind::Sparkles => view! {
            <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z" />
        }.into_any(),
        IconKind::ChevronLeft => view! {
            <path d="m15 18-6-6 6-6" />
        }.into_any(),
        IconKind::ChevronRight => view! {
            <path d="m9 18 6-6-6-6" />
        }.into_any(),
        IconKind::X => view! {
            <path d="M18 6 6 18" /><path d="m6 6 12 12" />
        }.into_any(),
        IconKind::Maximize2 => view! {
            <polyline points="15 3 21 3 21 9" /><polyline points="9 21 3 21 3 15" />
            <line x1="21" x2="14" y1="3" y2="10" /><line x1="3" x2="10" y1="21" y2="14" />
        }.into_any(),
        IconKind::Check => view! {
            <path d="M20 6 9 17l-5-5" />
        }.into_any(),
        IconKind::Image => view! {
            <rect width="18" height="18" x="3" y="3" rx="2" ry="2" />
            <circle cx="9" cy="9" r="2" />
            <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21" />
        }.into_any(),
        IconKind::Droplet => view! {
            <path d="M12 22a7 7 0 0 0 7-7c0-2-1-3.9-3-5.5s-3.5-4-4-6.5c-.5 2.5-2 4.9-4 6.5C6 11.1 5 13 5 15a7 7 0 0 0 7 7z" />
        }.into_any(),
        IconKind::Map => view! {
            <path d="M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z" />
            <path d="M15 5.764v15" /><path d="M9 3.236v15" />
        }.into_any(),
        IconKind::Users => view! {
            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
            <circle cx="9" cy="7" r="4" />
            <path d="M22 21v-2a4 4 0 0 0-3-3.87" /><path d="M16 3.13a4 4 0 0 1 0 7.75" />
        }.into_any(),
        IconKind::Thermometer => view! {
            <path d="M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0Z" />
        }.into_any(),
        IconKind::Bot => view! {
            <path d="M12 8V4H8" /><rect width="16" height="12" x="4" y="8" rx="2" />
            <path d="M2 14h2" /><path d="M20 14h2" /><path d="M15 13v2" /><path d="M9 13v2" />
        }.into_any(),
        IconKind::Camera => view! {
            <path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z" />
            <circle cx="12" cy="13" r="3" />
        }.into_any(),
        IconKind::ShieldAlert => view! {
            <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
            <path d="M12 8v4" /><path d="M12 16h.01" />
        }.into_any(),
        IconKind::Github => view! {
            <path fill-rule="evenodd" clip-rule="evenodd" d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0 0 22 12.017C22 6.484 17.522 2 12 2z" />
        }.into_any(),
        IconKind::Linkedin => view! {
            <path d="M19 3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14m-.5 15.5v-5.3a3.26 3.26 0 0 0-3.26-3.26c-.85 0-1.84.52-2.28 1.3v-1.11h-2.79v8.37h2.79v-4.93c0-.77.62-1.4 1.39-1.4a1.4 1.4 0 0 1 1.4 1.4v4.93h2.75M6.46 10.9h2.76v8.37H6.46V10.9M7.84 6.2a1.62 1.62 0 0 0-1.62 1.62c0 .89.73 1.62 1.62 1.62.89 0 1.62-.73 1.62-1.62 0-.89-.73-1.62-1.62-1.62z" />
        }.into_any(),
        IconKind::Instagram => view! {
            <path d="M12 2.163c3.204 0 3.584.012 4.85.07 3.252.148 4.771 1.691 4.919 4.919.058 1.265.069 1.645.069 4.849 0 3.205-.012 3.584-.069 4.849-.149 3.225-1.664 4.771-4.919 4.919-1.266.058-1.644.07-4.85.07-3.204 0-3.584-.012-4.849-.07-3.26-.149-4.771-1.699-4.919-4.92-.058-1.265-.07-1.644-.07-4.849 0-3.204.013-3.583.07-4.849.149-3.227 1.664-4.771 4.919-4.919 1.266-.057 1.645-.069 4.849-.069zm0-2.163c-3.259 0-3.667.014-4.947.072-4.358.2-6.78 2.618-6.98 6.98-.059 1.281-.073 1.689-.073 4.948 0 3.259.014 3.668.072 4.948.2 4.358 2.618 6.78 6.98 6.98 1.281.058 1.689.072 4.948.072 3.259 0 3.668-.014 4.948-.072 4.354-.2 6.782-2.618 6.979-6.98.059-1.28.073-1.689.073-4.948 0-3.259-.014-3.667-.072-4.947-.196-4.354-2.617-6.78-6.979-6.98-1.281-.059-1.69-.073-4.949-.073zm0 5.838c-3.403 0-6.162 2.759-6.162 6.162s2.759 6.163 6.162 6.163 6.162-2.759 6.162-6.163c0-3.403-2.759-6.162-6.162-6.162zm0 10.162c-2.209 0-4-1.79-4-4 0-2.209 1.791-4 4-4s4 1.791 4 4c0 2.21-1.791 4-4 4zm6.406-11.845c-.796 0-1.441.645-1.441 1.44s.645 1.44 1.441 1.44c.795 0 1.439-.645 1.439-1.44s-.644-1.44-1.439-1.44z" />
        }.into_any(),
        IconKind::TikTok => view! {
            <path d="M19.59 6.69a4.83 4.83 0 0 1-3.77-4.25V2h-3.45v13.67a2.89 2.89 0 0 1-5.2 1.74 2.89 2.89 0 0 1 2.31-4.64 2.93 2.93 0 0 1 .88.13V9.4a6.84 6.84 0 0 0-1-.05A6.33 6.33 0 0 0 3 15.68 6.34 6.34 0 0 0 9.34 22a6.34 6.34 0 0 0 6.33-6.32V8.65a8.3 8.3 0 0 0 4.92 1.6V6.79a5 5 0 0 1-1-.1z" />
        }.into_any(),
        IconKind::Bilibili => view! {
            <path d="M17.813 4.653h.854c1.51.054 2.769.578 3.774 1.574 1.004.995 1.524 2.249 1.56 3.76v7.36c-.036 1.51-.556 2.769-1.56 3.773-.995 1.004-2.249 1.52-3.76 1.56H5.32c-1.51-.04-2.768-.56-3.773-1.56C.543 20.116.023 18.857 0 17.347V9.987c.023-1.511.543-2.765 1.547-3.76 1.005-.996 2.263-1.52 3.773-1.574h.774l-1.174-1.12a1.234 1.234 0 0 1-.373-.906c0-.356.124-.658.373-.907l.08-.08c.249-.249.551-.373.907-.373.355 0 .658.124.906.373L10.027 4.653h3.947l3.213-3.03c.249-.249.551-.373.907-.373.355 0 .657.124.906.373l.08.08c.249.249.373.551.373.907 0 .355-.124.658-.373.906zM5.32 6.68c-.942.036-1.724.364-2.346.987-.623.622-.951 1.404-.987 2.346v7.36c.036.943.364 1.725.987 2.347.622.622 1.404.951 2.346.987h13.346c.943-.036 1.725-.365 2.347-.987.622-.622.95-1.404.987-2.347V10.013c-.037-.942-.365-1.724-.987-2.346-.622-.623-1.404-.951-2.347-.987zm2.347 4.027c.462 0 .853.169 1.173.506.32.338.48.747.48 1.227 0 .48-.16.889-.48 1.226-.32.338-.711.507-1.173.507-.48 0-.889-.169-1.227-.507-.338-.337-.507-.746-.507-1.226 0-.48.169-.889.507-1.227.338-.337.747-.506 1.227-.506zm8.666 0c.48 0 .889.169 1.227.506.338.338.507.747.507 1.227 0 .48-.169.889-.507 1.226-.338.338-.747.507-1.227.507-.462 0-.853-.169-1.173-.507-.32-.337-.48-.746-.48-1.226 0-.48.16-.889.48-1.227.32-.337.711-.506 1.173-.506z" />
        }.into_any(),
        IconKind::Facebook => view! {
            <path d="M24 12.073c0-6.627-5.373-12-12-12s-12 5.373-12 12c0 5.99 4.388 10.954 10.125 11.854v-8.385H7.078v-3.47h3.047V9.43c0-3.007 1.792-4.669 4.533-4.669 1.312 0 2.686.235 2.686.235v2.953H15.83c-1.491 0-1.956.925-1.956 1.874v2.25h3.328l-.532 3.47h-2.796v8.385C19.612 23.027 24 18.062 24 12.073z" />
        }.into_any(),
        IconKind::GoogleColab => view! {
            <path d="M16.941 6.941c-1.878 0-3.568.95-4.941 2.455-1.373-1.505-3.063-2.455-4.941-2.455C3.136 6.941 0 10.077 0 13.941s3.136 7 7.059 7c1.878 0 3.568-.95 4.941-2.455 1.373 1.505 3.063 2.455 4.941 2.455 3.923 0 7.059-3.136 7.059-7s-3.136-7-7.059-7zm-9.882 11.5c-2.485 0-4.5-2.015-4.5-4.5s2.015-4.5 4.5-4.5c1.47 0 2.784.71 3.618 1.809-.59.735-.97 1.666-.97 2.691 0 1.025.38 1.956.97 2.691-.834 1.099-2.148 1.809-3.618 1.809zm9.882 0c-1.47 0-2.784-.71-3.618-1.809.59-.735.97-1.666.97-2.691 0-1.025-.38-1.956-.97-2.691.834-1.099 2.148-1.809 3.618-1.809 2.485 0 4.5 2.015 4.5 4.5s-2.015 4.5-4.5 4.5z" />
        }.into_any(),
        IconKind::HuggingFace => view! {
            <path d="M12 2C6.477 2 2 6.477 2 12c0 2.215.72 4.263 1.94 5.922l-.658 2.373a.75.75 0 0 0 .918.918l2.373-.658A9.957 9.957 0 0 0 12 22c5.523 0 10-4.477 10-10S17.523 2 12 2zm-3.5 7a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zm7 0a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zm-7.9 6.2a.75.75 0 0 1 1.05.15 4.978 4.978 0 0 0 4.35 2.15c1.8 0 3.35-.95 4.35-2.15a.75.75 0 1 1 1.15.96 6.474 6.474 0 0 1-5.5 2.69 6.474 6.474 0 0 1-5.5-2.69.75.75 0 0 1 .1-.96z" />
        }.into_any(),
        IconKind::Kaggle => view! {
            <path d="M18.825 23.859c-.022.09-.117.141-.281.141h-3.139c-.187 0-.351-.082-.492-.248l-5.178-6.589-1.448 1.374v5.111c0 .235-.117.352-.351.352H5.068c-.234 0-.352-.117-.352-.352V.352c0-.235.118-.352.352-.352h2.868c.234 0 .351.117.351.352v13.312l6.233-6.425c.14-.141.293-.211.457-.211h3.35c.164 0 .258.07.281.211.024.164-.035.282-.176.352l-6.865 6.818 7.147 9.139c.14.164.187.293.14.387z" />
        }.into_any(),
    };

    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 24 24"
            width=size_str.clone()
            height=size_str
            fill=fill_attr
            stroke=stroke_attr
            stroke-width=if is_brand { "0" } else { stroke_width }
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            focusable="false"
            class=class_attr
            style=style_attr
        >
            {inner}
        </svg>
    }
}
