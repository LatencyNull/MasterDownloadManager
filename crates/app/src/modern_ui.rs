//! Modern Windows 11 Fluent desktop shell for Master Download Manager 1.0.0.
//! Replaces the legacy XP-style menu bar and cramped toolbar ribbon with a clean
//! navigation sidebar, instant search header, spacious contextual actions, and
//! an interactive empty-state card.

use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::app::{Cmd, View};
use crate::model::{self, Category};

pub const SIDEBAR_W: f32 = 216.0;
pub const HEADER_H: f32 = 58.0;
pub const FOOTER_H: f32 = 30.0;

#[derive(Clone, Copy)]
pub enum VectorIcon {
    All,
    Active,
    Completed,
    Video,
    Torrent,
    Archive,
    Plus,
    Play,
    Pause,
    Trash,
    Search,
    Menu,
    Clock,
    Settings,
    ChevronDown,
    Close,
    Refresh,
}

pub struct ShellSnapshot<'a> {
    pub view: View,
    pub total_count: usize,
    pub active_count: usize,
    pub complete_count: usize,
    pub video_count: usize,
    pub torrent_count: usize,
    pub compressed_count: usize,
    pub auto_extract: bool,
    pub queue_running: bool,
    pub resumable: bool,
    pub running: bool,
    pub deletable: bool,
    pub any_complete: bool,
    pub can_refresh: bool,
    pub speed_limit_on: bool,
    pub speed_limit_kb: u64,
    pub shown_count: usize,
    pub selected_count: usize,
    pub total_speed_bps: f64,
    pub search_query: &'a mut String,
    pub focus_search: bool,
    pub server_info: Option<String>,
}

pub struct ShellOutput {
    pub set_view: Option<View>,
    pub cmd: Option<Cmd>,
    pub torrent_menu_at: Option<Pos2>,
    pub main_menu_at: Option<Pos2>,
    pub list_rect: Rect,
}

struct Palette {
    sidebar_bg: Color32,
    sidebar_border: Color32,
    canvas_bg: Color32,
    header_bg: Color32,
    card_bg: Color32,
    card_border: Color32,
    nav_active: Color32,
    nav_active_border: Color32,
    nav_hover: Color32,
    btn_bg: Color32,
    btn_hover: Color32,
    btn_border: Color32,
    accent: Color32,
    accent_mid: Color32,
    accent_end: Color32,
    accent_text: Color32,
    accent_soft: Color32,
    input_bg: Color32,
    input_border: Color32,
    text: Color32,
    muted: Color32,
    disabled: Color32,
    success: Color32,
}

impl Palette {
    fn current() -> Self {
        let dark = crate::theme::dark_surface();
        if dark {
            Palette {
                sidebar_bg: Color32::from_rgb(17, 22, 34),
                sidebar_border: Color32::from_rgb(35, 43, 66),
                canvas_bg: Color32::from_rgb(20, 25, 39),
                header_bg: Color32::from_rgb(22, 28, 43),
                card_bg: Color32::from_rgb(27, 34, 52),
                card_border: Color32::from_rgb(44, 54, 82),
                nav_active: Color32::from_rgb(33, 41, 63),
                nav_active_border: Color32::from_rgb(56, 70, 106),
                nav_hover: Color32::from_rgb(27, 34, 52),
                btn_bg: Color32::from_rgb(30, 38, 58),
                btn_hover: Color32::from_rgb(39, 49, 74),
                btn_border: Color32::from_rgb(52, 64, 96),
                accent: Color32::from_rgb(34, 211, 238),
                accent_mid: Color32::from_rgb(59, 130, 246),
                accent_end: Color32::from_rgb(124, 92, 255),
                accent_text: Color32::from_rgb(255, 255, 255),
                accent_soft: Color32::from_rgba_unmultiplied(56, 189, 248, 32),
                input_bg: Color32::from_rgb(25, 31, 48),
                input_border: Color32::from_rgb(48, 58, 88),
                text: Color32::from_rgb(243, 246, 252),
                muted: Color32::from_rgb(148, 163, 184),
                disabled: Color32::from_rgb(82, 92, 114),
                success: Color32::from_rgb(74, 222, 128),
            }
        } else {
            Palette {
                sidebar_bg: Color32::from_rgb(234, 240, 248),
                sidebar_border: Color32::from_rgb(217, 225, 238),
                canvas_bg: Color32::from_rgb(244, 246, 251),
                header_bg: Color32::from_rgb(244, 246, 251),
                card_bg: Color32::from_rgb(255, 255, 255),
                card_border: Color32::from_rgb(220, 227, 239),
                nav_active: Color32::from_rgb(255, 255, 255),
                nav_active_border: Color32::from_rgb(212, 222, 238),
                nav_hover: Color32::from_rgb(223, 231, 244),
                btn_bg: Color32::from_rgb(247, 249, 253),
                btn_hover: Color32::from_rgb(237, 241, 248),
                btn_border: Color32::from_rgb(210, 218, 230),
                accent: Color32::from_rgb(29, 197, 255),
                accent_mid: Color32::from_rgb(59, 130, 246),
                accent_end: Color32::from_rgb(114, 79, 255),
                accent_text: Color32::from_rgb(255, 255, 255),
                accent_soft: Color32::from_rgba_unmultiplied(59, 130, 246, 26),
                input_bg: Color32::from_rgb(255, 255, 255),
                input_border: Color32::from_rgb(212, 220, 233),
                text: Color32::from_rgb(22, 26, 35),
                muted: Color32::from_rgb(100, 110, 125),
                disabled: Color32::from_rgb(162, 170, 184),
                success: Color32::from_rgb(15, 157, 88),
            }
        }
    }
}

pub fn is_active() -> bool {
    crate::theme::current().controls.button == crate::palette::ButtonLook::Fluent
}

pub fn tr<'a>(en: &'a str, es: &'a str) -> &'a str {
    let translated = crate::i18n::t(en);
    if translated != en {
        return translated;
    }
    if crate::i18n::code().starts_with("es") {
        es
    } else {
        en
    }
}

fn view_title(view: View) -> String {
    match view {
        View::All => tr("All Downloads", "Todas las descargas").to_owned(),
        View::Unfinished(_) => tr("In Progress", "En progreso").to_owned(),
        View::Finished(_) => tr("Completed", "Completadas").to_owned(),
        View::Cat(Category::Video) => tr("Videos", "Vídeos").to_owned(),
        View::Cat(Category::Torrents) => tr("Torrents", "Torrents").to_owned(),
        View::Cat(Category::Compressed) => tr("Archives", "Comprimidos").to_owned(),
        View::Cat(c) => c.shown(),
        View::Queue(q) => format!("{} #{}", tr("Queue", "Cola"), q + 1),
    }
}

pub fn paint_shell(ui: &mut Ui, full: Rect, snap: &mut ShellSnapshot<'_>) -> ShellOutput {
    let pal = Palette::current();
    let p = ui.painter().clone();
    let mut out = ShellOutput {
        set_view: None,
        cmd: None,
        torrent_menu_at: None,
        main_menu_at: None,
        list_rect: Rect::NOTHING,
    };

    // Full canvas background.
    p.rect_filled(full, 0.0, pal.canvas_bg);

    // 1. Left Navigation Sidebar.
    let sidebar = Rect::from_min_max(full.min, pos2(full.min.x + SIDEBAR_W, full.max.y));
    p.rect_filled(sidebar, 0.0, pal.sidebar_bg);
    p.line_segment(
        [pos2(sidebar.max.x, sidebar.min.y), pos2(sidebar.max.x, sidebar.max.y)],
        Stroke::new(1.0, pal.sidebar_border),
    );

    // Brand Header.
    let icon_rect = Rect::from_min_size(pos2(sidebar.min.x + 16.0, sidebar.min.y + 15.0), vec2(26.0, 26.0));
    egui::Image::new(egui::include_image!("../assets/icons/app/mdm-32.png")).paint_at(ui, icon_rect);
    p.text(
        pos2(sidebar.min.x + 50.0, sidebar.min.y + 20.0),
        Align2::LEFT_TOP,
        "Master DM",
        FontId::proportional(14.5),
        pal.text,
    );
    let ver_rect = Rect::from_min_size(pos2(sidebar.min.x + 132.0, sidebar.min.y + 19.0), vec2(44.0, 17.0));
    p.rect_filled(ver_rect, 4.0, pal.accent_soft);
    p.text(
        ver_rect.center(),
        Align2::CENTER_CENTER,
        concat!("v", env!("CARGO_PKG_VERSION")),
        FontId::proportional(10.5),
        pal.accent_mid,
    );

    // Primary CTA: + Nueva Descarga.
    let btn_x = sidebar.min.x + 14.0;
    let btn_w = SIDEBAR_W - 28.0;
    let add_rect = Rect::from_min_size(pos2(btn_x, sidebar.min.y + 56.0), vec2(btn_w, 34.0));
    if paint_button(
        ui,
        add_rect,
        VectorIcon::Plus,
        tr("New Download", "Nueva Descarga"),
        true,
        true,
        &pal,
        "modern-add-url",
    ) {
        out.cmd = Some(Cmd::AddUrl);
    }

    // Secondary CTA: + Torrent / Magnet with dropdown split.
    let tor_rect = Rect::from_min_size(pos2(btn_x, sidebar.min.y + 98.0), vec2(btn_w - 30.0, 30.0));
    if paint_button(
        ui,
        tor_rect,
        VectorIcon::Torrent,
        tr("Add Torrent", "Añadir Torrent"),
        true,
        false,
        &pal,
        "modern-add-torrent",
    ) {
        out.cmd = Some(Cmd::OpenTorrentFile);
    }
    let drop_rect = Rect::from_min_size(pos2(tor_rect.max.x + 4.0, sidebar.min.y + 98.0), vec2(26.0, 30.0));
    if paint_icon_button(
        ui,
        drop_rect,
        VectorIcon::ChevronDown,
        tr("Magnet link, RSS & Torrent options", "Enlace Magnet, RSS y opciones de Torrent"),
        true,
        &pal,
        "modern-torrent-drop",
    ) {
        out.torrent_menu_at = Some(pos2(btn_x, drop_rect.max.y + 4.0));
    }

    // Navigation Rail Items.
    let nav_items: [(View, VectorIcon, &str, usize); 6] = [
        (View::All, VectorIcon::All, tr("All Downloads", "Todas las descargas"), snap.total_count),
        (View::Unfinished(None), VectorIcon::Active, tr("In Progress", "En progreso"), snap.active_count),
        (View::Finished(None), VectorIcon::Completed, tr("Completed", "Completadas"), snap.complete_count),
        (View::Cat(Category::Video), VectorIcon::Video, tr("Videos", "Vídeos"), snap.video_count),
        (View::Cat(Category::Torrents), VectorIcon::Torrent, "Torrents", snap.torrent_count),
        (View::Cat(Category::Compressed), VectorIcon::Archive, tr("Archives", "Comprimidos"), snap.compressed_count),
    ];

    let mut nav_y = sidebar.min.y + 144.0;
    for (idx, (v, icon, label, count)) in nav_items.iter().enumerate() {
        let rc = Rect::from_min_size(pos2(sidebar.min.x + 10.0, nav_y), vec2(SIDEBAR_W - 20.0, 32.0));
        let active = snap.view == *v;
        if paint_nav_row(ui, rc, *icon, label, Some(*count), active, false, &pal, idx) {
            out.set_view = Some(*v);
        }
        nav_y += 35.0;
    }

    // Bottom Sidebar Footer Tools.
    let footer_top = (sidebar.max.y - 122.0).max(nav_y + 12.0);
    p.line_segment(
        [pos2(sidebar.min.x + 14.0, footer_top), pos2(sidebar.max.x - 14.0, footer_top)],
        Stroke::new(1.0, pal.sidebar_border),
    );

    let toggle_rc = Rect::from_min_size(pos2(sidebar.min.x + 10.0, footer_top + 10.0), vec2(SIDEBAR_W - 20.0, 32.0));
    if paint_toggle_row(
        ui,
        toggle_rc,
        VectorIcon::Archive,
        tr("Auto-Extract", "Auto-Extracción"),
        snap.auto_extract,
        &pal,
    ) {
        out.cmd = Some(Cmd::ToggleAutoExtract);
    }

    let sched_rc = Rect::from_min_size(pos2(sidebar.min.x + 10.0, footer_top + 45.0), vec2(SIDEBAR_W - 20.0, 32.0));
    if paint_nav_row(
        ui,
        sched_rc,
        VectorIcon::Clock,
        tr("Scheduler", "Programador"),
        None,
        false,
        snap.queue_running,
        &pal,
        90,
    ) {
        out.cmd = Some(Cmd::Scheduler);
    }

    let opt_rc = Rect::from_min_size(pos2(sidebar.min.x + 10.0, footer_top + 80.0), vec2(SIDEBAR_W - 20.0, 32.0));
    if paint_nav_row(
        ui,
        opt_rc,
        VectorIcon::Settings,
        tr("Settings", "Configuración"),
        None,
        false,
        false,
        &pal,
        91,
    ) {
        out.cmd = Some(Cmd::Options);
    }

    // 2. Right Pane: Top Header + List + Footer.
    let main_left = sidebar.max.x + 1.0;
    let header_rect = Rect::from_min_max(pos2(main_left, full.min.y), pos2(full.max.x, full.min.y + HEADER_H));
    p.rect_filled(header_rect, 0.0, pal.header_bg);
    p.line_segment(
        [pos2(header_rect.min.x, header_rect.max.y), pos2(header_rect.max.x, header_rect.max.y)],
        Stroke::new(1.0, pal.sidebar_border),
    );

    // Header Title + Live Subtitle.
    let title = view_title(snap.view);
    p.text(
        pos2(header_rect.min.x + 18.0, header_rect.min.y + 11.0),
        Align2::LEFT_TOP,
        &title,
        FontId::proportional(17.0),
        pal.text,
    );
    let sub = if snap.active_count > 0 && snap.total_speed_bps > 0.0 {
        format!(
            "{} {} • ↓ {}",
            snap.shown_count,
            tr("items", "elementos"),
            model::rate(snap.total_speed_bps)
        )
    } else {
        format!("{} {}", snap.shown_count, tr("items", "elementos"))
    };
    p.text(
        pos2(header_rect.min.x + 18.0, header_rect.min.y + 34.0),
        Align2::LEFT_TOP,
        sub,
        FontId::proportional(11.5),
        pal.muted,
    );

    // Header Right Controls (laid out right-to-left cleanly so labels never overlap/truncate).
    let ctrl_y = header_rect.min.y + 13.0;
    let mut rx = header_rect.max.x - 14.0;

    // Hamburger Menu button (☰).
    let menu_rc = Rect::from_min_size(pos2(rx - 32.0, ctrl_y), vec2(32.0, 32.0));
    if paint_icon_button(
        ui,
        menu_rc,
        VectorIcon::Menu,
        tr("Menu (Tasks, File, View, Help)", "Menú principal (Tareas, Archivo, Ver, Ayuda)"),
        true,
        &pal,
        "modern-main-menu",
    ) {
        out.main_menu_at = Some(pos2(menu_rc.max.x - 180.0, menu_rc.max.y + 4.0));
    }
    rx = menu_rc.min.x - 8.0;

    // Responsive button text vs icon-only depending on available header width.
    let wide = header_rect.width() >= 680.0;

    // Delete / Clean Completed contextual button.
    let (del_label, del_enabled, del_cmd) = if snap.deletable && snap.selected_count > 0 {
        (tr("Delete", "Eliminar"), true, Cmd::Remove)
    } else if snap.any_complete {
        (tr("Clean", "Limpiar"), true, Cmd::DeleteCompleted)
    } else {
        (tr("Delete", "Eliminar"), false, Cmd::Remove)
    };
    let del_w = if wide { 86.0 } else { 32.0 };
    let del_rc = Rect::from_min_size(pos2(rx - del_w, ctrl_y), vec2(del_w, 32.0));
    if wide {
        if paint_button(ui, del_rc, VectorIcon::Trash, del_label, del_enabled, false, &pal, "modern-del") {
            out.cmd = Some(del_cmd);
        }
    } else if paint_icon_button(ui, del_rc, VectorIcon::Trash, del_label, del_enabled, &pal, "modern-del") {
        out.cmd = Some(del_cmd);
    }
    rx = del_rc.min.x - 6.0;

    // Stop button.
    let stop_label = tr("Stop", "Detener");
    let stop_w = if wide { 84.0 } else { 32.0 };
    let stop_rc = Rect::from_min_size(pos2(rx - stop_w, ctrl_y), vec2(stop_w, 32.0));
    if wide {
        if paint_button(ui, stop_rc, VectorIcon::Pause, stop_label, snap.running, false, &pal, "modern-stop") {
            out.cmd = Some(Cmd::Stop);
        }
    } else if paint_icon_button(ui, stop_rc, VectorIcon::Pause, stop_label, snap.running, &pal, "modern-stop") {
        out.cmd = Some(Cmd::Stop);
    }
    rx = stop_rc.min.x - 6.0;

    // Resume button.
    let res_label = tr("Resume", "Reanudar");
    let res_w = if wide { 94.0 } else { 32.0 };
    let res_rc = Rect::from_min_size(pos2(rx - res_w, ctrl_y), vec2(res_w, 32.0));
    if wide {
        if paint_button(ui, res_rc, VectorIcon::Play, res_label, snap.resumable, false, &pal, "modern-resume") {
            out.cmd = Some(Cmd::Resume);
        }
    } else if paint_icon_button(ui, res_rc, VectorIcon::Play, res_label, snap.resumable, &pal, "modern-resume") {
        out.cmd = Some(Cmd::Resume);
    }
    rx = res_rc.min.x - 6.0;

    // Refresh link button (visible when a single uncompleted/idle download is selected)
    if snap.can_refresh {
        let ref_label = tr("Refresh Link", "Refrescar enlace");
        let ref_w = if wide { 132.0 } else { 32.0 };
        let ref_rc = Rect::from_min_size(pos2(rx - ref_w, ctrl_y), vec2(ref_w, 32.0));
        if wide {
            if paint_button(ui, ref_rc, VectorIcon::Refresh, ref_label, true, false, &pal, "modern-refresh") {
                out.cmd = Some(Cmd::RefreshAddress);
            }
        } else if paint_icon_button(ui, ref_rc, VectorIcon::Refresh, ref_label, true, &pal, "modern-refresh") {
            out.cmd = Some(Cmd::RefreshAddress);
        }
        rx = ref_rc.min.x - 6.0;
    }
    rx -= 4.0;

    // Instant Search Input Box.
    let search_w = (rx - (header_rect.min.x + 210.0)).clamp(120.0, 220.0);
    if rx - search_w >= header_rect.min.x + 170.0 {
        let search_rc = Rect::from_min_size(pos2(rx - search_w, ctrl_y), vec2(search_w, 32.0));
        paint_search_box(ui, search_rc, snap.search_query, snap.focus_search, &pal);
    }

    // 3. Bottom Status Footer.
    let footer_rect = Rect::from_min_max(pos2(main_left, full.max.y - FOOTER_H), full.max);
    p.line_segment(
        [pos2(footer_rect.min.x, footer_rect.min.y), pos2(footer_rect.max.x, footer_rect.min.y)],
        Stroke::new(1.0, pal.sidebar_border),
    );
    let mut status_left = format!("{} {}", snap.shown_count, tr("downloads", "descargas"));
    if snap.selected_count > 1 {
        status_left.push_str(&format!("  •  {} {}", snap.selected_count, tr("selected", "seleccionadas")));
    }
    if snap.active_count > 0 {
        status_left.push_str(&format!(
            "  •  {} {} ({})",
            snap.active_count,
            tr("active", "activas"),
            model::rate(snap.total_speed_bps)
        ));
    }
    if let Some(srv) = &snap.server_info {
        status_left.push_str(&format!("  •  {srv}"));
    }
    p.text(
        pos2(footer_rect.min.x + 16.0, footer_rect.center().y),
        Align2::LEFT_CENTER,
        status_left,
        FontId::proportional(11.5),
        pal.muted,
    );

    // Speed Limiter Quick Pill in footer right.
    let speed_label = if snap.speed_limit_on {
        format!("↓ {}", model::rate((snap.speed_limit_kb * 1024) as f64))
    } else {
        tr("Limit: Off", "Límite: Off").to_owned()
    };
    let lim_rc = Rect::from_min_size(pos2(footer_rect.max.x - 240.0, footer_rect.min.y + 4.0), vec2(114.0, 22.0));
    if paint_compact_pill(ui, lim_rc, VectorIcon::Settings, &speed_label, snap.speed_limit_on, &pal) {
        out.cmd = Some(if snap.speed_limit_on { Cmd::LimiterOff } else { Cmd::LimiterOn });
    }

    // Queue Quick Pill in footer right.
    let (q_label, q_icon, q_cmd) = if snap.queue_running {
        (tr("Stop Queue", "Detener cola"), VectorIcon::Pause, Cmd::StopQueue(0))
    } else {
        (tr("Start Queue", "Iniciar cola"), VectorIcon::Play, Cmd::StartQueue(0))
    };
    let q_rc = Rect::from_min_size(pos2(footer_rect.max.x - 118.0, footer_rect.min.y + 4.0), vec2(106.0, 22.0));
    if paint_compact_pill(ui, q_rc, q_icon, q_label, snap.queue_running, &pal) {
        out.cmd = Some(q_cmd);
    }

    // List Rect.
    out.list_rect = Rect::from_min_max(
        pos2(main_left + 12.0, header_rect.max.y + 10.0),
        pos2(full.max.x - 12.0, footer_rect.min.y - 8.0),
    );
    out
}

pub fn paint_empty_state(
    ui: &mut Ui,
    body: Rect,
    has_filters: bool,
    has_search: bool,
    has_items: bool,
) -> Option<Cmd> {
    let pal = Palette::current();
    let p = ui.painter().clone();
    let card_w = (body.width() - 32.0).clamp(280.0, 460.0);
    let card_h = 224.0;
    let card = Rect::from_center_size(body.center(), vec2(card_w, card_h));

    p.rect_filled(card, 12.0, pal.card_bg);
    p.rect_stroke(card, 12.0, Stroke::new(1.0, pal.card_border), StrokeKind::Inside);

    // Top circular cyan-to-violet frosted emblem.
    let emblem_c = pos2(card.center().x, card.min.y + 44.0);
    p.circle_filled(emblem_c, 22.0, pal.accent_soft);
    paint_gradient_ring(&p, emblem_c, 21.5, 2.2, pal.accent, pal.accent_mid, pal.accent_end);
    draw_vector_icon(&p, VectorIcon::All, emblem_c, 20.0, pal.accent_mid);

    let (title, subtitle) = if has_search || has_filters {
        (
            tr("No matching downloads", "Sin resultados"),
            tr(
                "No downloads match your current search or column filters.",
                "Ninguna descarga coincide con tu búsqueda o filtros actuales.",
            ),
        )
    } else if has_items {
        (
            tr("Nothing here yet", "No hay descargas aquí"),
            tr(
                "This section doesn't have any downloads yet.",
                "Esta sección aún no tiene descargas registradas.",
            ),
        )
    } else {
        (
            tr("Ready to download", "Listo para descargar"),
            tr(
                "Paste a link (Ctrl+V), drop a .torrent file, or add a video.",
                "Pega un enlace (Ctrl+V), suelta un .torrent o añade un vídeo.",
            ),
        )
    };

    p.text(
        pos2(card.center().x, card.min.y + 84.0),
        Align2::CENTER_TOP,
        title,
        FontId::proportional(16.0),
        pal.text,
    );
    p.text(
        pos2(card.center().x, card.min.y + 110.0),
        Align2::CENTER_TOP,
        subtitle,
        FontId::proportional(12.0),
        pal.muted,
    );

    let btn_y = card.min.y + 154.0;
    if has_search || has_filters {
        let rc = Rect::from_center_size(pos2(card.center().x, btn_y + 16.0), vec2(150.0, 34.0));
        if paint_button(ui, rc, VectorIcon::Close, tr("Clear Filters", "Limpiar filtros"), true, true, &pal, "empty-clear") {
            return Some(Cmd::ClearFilters);
        }
    } else if has_items {
        let rc = Rect::from_center_size(pos2(card.center().x, btn_y + 16.0), vec2(170.0, 34.0));
        if paint_button(ui, rc, VectorIcon::All, tr("Show All Downloads", "Ver todas las descargas"), true, true, &pal, "empty-all") {
            return Some(Cmd::ShowAll);
        }
    } else {
        let gap = 8.0;
        let w1 = 136.0;
        let w2 = 122.0;
        let w3 = 122.0;
        let total = w1 + w2 + w3 + gap * 2.0;
        let mut bx = card.center().x - total / 2.0;
        let r1 = Rect::from_min_size(pos2(bx, btn_y), vec2(w1, 34.0));
        if paint_button(ui, r1, VectorIcon::Plus, tr("Add URL", "Añadir URL"), true, true, &pal, "empty-url") {
            return Some(Cmd::AddUrl);
        }
        bx += w1 + gap;
        let r2 = Rect::from_min_size(pos2(bx, btn_y), vec2(w2, 34.0));
        if paint_button(ui, r2, VectorIcon::Torrent, "Torrent", true, false, &pal, "empty-tor") {
            return Some(Cmd::OpenTorrentFile);
        }
        bx += w2 + gap;
        let r3 = Rect::from_min_size(pos2(bx, btn_y), vec2(w3, 34.0));
        if paint_button(ui, r3, VectorIcon::Video, tr("Video", "Vídeo"), true, false, &pal, "empty-vid") {
            return Some(Cmd::VideoPage);
        }
    }
    None
}

fn paint_search_box(ui: &mut Ui, rc: Rect, query: &mut String, focus_req: bool, pal: &Palette) {
    let edit_id = egui::Id::unique("modern-search-input");
    let focused = ui.memory(|m| m.has_focus(edit_id));
    if focus_req {
        ui.memory_mut(|m| m.request_focus(edit_id));
    }
    let p = ui.painter().clone();
    p.rect_filled(rc, 8.0, pal.input_bg);
    let border = if focused { pal.accent_mid } else { pal.input_border };
    p.rect_stroke(rc, 8.0, Stroke::new(if focused { 1.4 } else { 1.0 }, border), StrokeKind::Inside);

    draw_vector_icon(
        &p,
        VectorIcon::Search,
        pos2(rc.min.x + 14.0, rc.center().y),
        13.0,
        if focused { pal.accent_mid } else { pal.muted },
    );

    let clear_w = if query.is_empty() { 8.0 } else { 26.0 };
    let text_rc = Rect::from_min_max(pos2(rc.min.x + 28.0, rc.min.y + 6.0), pos2(rc.max.x - clear_w, rc.max.y - 4.0));
    let te = egui::TextEdit::singleline(query)
        .id(edit_id)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .font(FontId::proportional(12.5))
        .text_color(pal.text)
        .hint_text(tr("Search downloads...", "Buscar descargas..."))
        .desired_width(text_rc.width());
    ui.put(text_rc, te);

    if !query.is_empty() {
        let clr_rc = Rect::from_min_size(pos2(rc.max.x - 24.0, rc.min.y + 4.0), vec2(20.0, 24.0));
        let resp = ui.interact(clr_rc, egui::Id::unique("modern-search-clear"), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        draw_vector_icon(
            &p,
            VectorIcon::Close,
            clr_rc.center(),
            10.0,
            if resp.hovered() { pal.text } else { pal.muted },
        );
        if resp.clicked() {
            query.clear();
        }
    }
}

fn paint_nav_row(
    ui: &mut Ui,
    rc: Rect,
    icon: VectorIcon,
    label: &str,
    count: Option<usize>,
    active: bool,
    dot_green: bool,
    pal: &Palette,
    salt: usize,
) -> bool {
    let resp = ui.interact(rc, egui::Id::unique(("modern-nav", salt)), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter();
    if active {
        p.rect_filled(rc, 6.0, pal.nav_active);
        p.rect_stroke(rc, 6.0, Stroke::new(1.0, pal.nav_active_border), StrokeKind::Inside);
        let pill = Rect::from_min_size(pos2(rc.min.x + 2.0, rc.min.y + 7.0), vec2(3.0, rc.height() - 14.0));
        paint_h_gradient_rect(p, pill, 1.5, pal.accent, pal.accent_mid, pal.accent_end);
    } else if resp.hovered() {
        p.rect_filled(rc, 6.0, pal.nav_hover);
    }

    let icon_color = if active { pal.accent_mid } else { pal.muted };
    draw_vector_icon(p, icon, pos2(rc.min.x + 20.0, rc.center().y), 14.5, icon_color);

    p.text(
        pos2(rc.min.x + 36.0, rc.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        if active { pal.text } else { pal.muted.lerp_to_gamma(pal.text, 0.7) },
    );

    if let Some(n) = count {
        let badge_text = n.to_string();
        let badge_w = (badge_text.len() as f32 * 7.0 + 10.0).max(22.0);
        let badge_rc = Rect::from_min_size(
            pos2(rc.max.x - badge_w - 8.0, rc.center().y - 9.0),
            vec2(badge_w, 18.0),
        );
        p.rect_filled(badge_rc, 9.0, if active { pal.accent_soft } else { pal.btn_bg });
        p.text(
            badge_rc.center(),
            Align2::CENTER_CENTER,
            badge_text,
            FontId::proportional(10.5),
            if active { pal.accent_mid } else { pal.muted },
        );
    } else if dot_green {
        p.circle_filled(pos2(rc.max.x - 14.0, rc.center().y), 4.0, pal.success);
    }
    resp.clicked()
}

fn paint_toggle_row(
    ui: &mut Ui,
    rc: Rect,
    icon: VectorIcon,
    label: &str,
    on: bool,
    pal: &Palette,
) -> bool {
    let resp = ui.interact(rc, egui::Id::unique("modern-auto-extract"), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rc, 6.0, pal.nav_hover);
    }
    draw_vector_icon(p, icon, pos2(rc.min.x + 20.0, rc.center().y), 14.5, if on { pal.accent_mid } else { pal.muted });
    p.text(
        pos2(rc.min.x + 36.0, rc.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        pal.text,
    );

    // Windows 11 pill switch.
    let sw_rc = Rect::from_min_size(pos2(rc.max.x - 42.0, rc.center().y - 9.0), vec2(34.0, 18.0));
    if on {
        paint_h_gradient_rect(p, sw_rc, 9.0, pal.accent, pal.accent_mid, pal.accent_end);
        p.circle_filled(pos2(sw_rc.max.x - 9.0, sw_rc.center().y), 6.0, pal.accent_text);
    } else {
        p.rect_filled(sw_rc, 9.0, pal.input_bg);
        p.rect_stroke(sw_rc, 9.0, Stroke::new(1.0, pal.muted), StrokeKind::Inside);
        p.circle_filled(pos2(sw_rc.min.x + 9.0, sw_rc.center().y), 5.0, pal.muted);
    }
    resp.clicked()
}

/// Paints a smooth 3-stop horizontal gradient inside a rounded rectangle (`left -> mid -> right`).
pub fn paint_h_gradient_rect(
    p: &egui::Painter,
    rc: Rect,
    radius: f32,
    left: Color32,
    mid: Color32,
    right: Color32,
) {
    if !rc.is_positive() {
        return;
    }
    let r = radius.clamp(0.0, (rc.width() * 0.5).min(rc.height() * 0.5));
    let sample_color = |t: f32| -> Color32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.5 {
            left.lerp_to_gamma(mid, t * 2.0)
        } else {
            mid.lerp_to_gamma(right, (t - 0.5) * 2.0)
        }
    };

    let mut cols: Vec<(f32, f32, f32)> = Vec::with_capacity(20);
    let corner_steps = 7usize;
    if r > 0.25 {
        for i in 0..=corner_steps {
            let theta = std::f32::consts::PI - (i as f32 / corner_steps as f32) * std::f32::consts::FRAC_PI_2;
            let x = rc.min.x + r + r * theta.cos();
            let dy = r * theta.sin();
            cols.push((x, rc.min.y + r - dy, rc.max.y - r + dy));
        }
    } else {
        cols.push((rc.min.x, rc.min.y, rc.max.y));
    }

    let mid_x = rc.center().x;
    if mid_x > rc.min.x + r + 0.5 && mid_x < rc.max.x - r - 0.5 {
        cols.push((mid_x, rc.min.y, rc.max.y));
    }

    if r > 0.25 {
        for i in 0..=corner_steps {
            let theta = std::f32::consts::FRAC_PI_2 - (i as f32 / corner_steps as f32) * std::f32::consts::FRAC_PI_2;
            let x = rc.max.x - r + r * theta.cos();
            let dy = r * theta.sin();
            cols.push((x, rc.min.y + r - dy, rc.max.y - r + dy));
        }
    } else {
        cols.push((rc.max.x, rc.min.y, rc.max.y));
    }

    let mut mesh = egui::epaint::Mesh::default();
    let w = rc.width().max(1.0);
    for (x, y_top, y_bot) in &cols {
        let c = sample_color((*x - rc.min.x) / w);
        mesh.vertices.push(egui::epaint::Vertex {
            pos: pos2(*x, *y_top),
            uv: egui::epaint::WHITE_UV,
            color: c,
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: pos2(*x, *y_bot),
            uv: egui::epaint::WHITE_UV,
            color: c,
        });
    }
    for i in 0..(cols.len().saturating_sub(1)) {
        let a = (i * 2) as u32;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        mesh.indices.extend_from_slice(&[a, b, c, b, d, c]);
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Paints a circular gradient ring shaded horizontally from cyan (`left`) through `mid` to violet (`right`).
fn paint_gradient_ring(
    p: &egui::Painter,
    center: Pos2,
    radius: f32,
    width: f32,
    left: Color32,
    mid: Color32,
    right: Color32,
) {
    let segs = 36usize;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let am = (a0 + a1) * 0.5;
        let t = (am.cos() * 0.5 + 0.5).clamp(0.0, 1.0);
        let col = if t <= 0.5 {
            left.lerp_to_gamma(mid, t * 2.0)
        } else {
            mid.lerp_to_gamma(right, (t - 0.5) * 2.0)
        };
        let p0 = pos2(center.x + radius * a0.cos(), center.y + radius * a0.sin());
        let p1 = pos2(center.x + radius * a1.cos(), center.y + radius * a1.sin());
        p.line_segment([p0, p1], Stroke::new(width, col));
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_button(
    ui: &mut Ui,
    rc: Rect,
    icon: VectorIcon,
    label: &str,
    enabled: bool,
    primary: bool,
    pal: &Palette,
    id: &'static str,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rc, egui::Id::unique(id), sense);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let fg = if !enabled {
        let bg = pal.btn_bg.gamma_multiply(0.55);
        let border = pal.btn_border.gamma_multiply(0.45);
        p.rect_filled(rc, 8.0, bg);
        p.rect_stroke(rc, 8.0, Stroke::new(1.0, border), StrokeKind::Inside);
        pal.disabled
    } else if primary {
        let (c0, c1, c2) = if resp.is_pointer_button_down_on() {
            (
                pal.accent.lerp_to_gamma(Color32::BLACK, 0.14),
                pal.accent_mid.lerp_to_gamma(Color32::BLACK, 0.14),
                pal.accent_end.lerp_to_gamma(Color32::BLACK, 0.14),
            )
        } else if resp.hovered() {
            (
                pal.accent.lerp_to_gamma(Color32::WHITE, 0.12),
                pal.accent_mid.lerp_to_gamma(Color32::WHITE, 0.10),
                pal.accent_end.lerp_to_gamma(Color32::WHITE, 0.10),
            )
        } else {
            (pal.accent, pal.accent_mid, pal.accent_end)
        };
        paint_h_gradient_rect(p, rc, 8.0, c0, c1, c2);
        p.rect_stroke(
            rc,
            8.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
            StrokeKind::Inside,
        );
        pal.accent_text
    } else {
        let fill = if resp.is_pointer_button_down_on() {
            pal.btn_hover.lerp_to_gamma(Color32::BLACK, 0.05)
        } else if resp.hovered() {
            pal.btn_hover
        } else {
            pal.btn_bg
        };
        p.rect_filled(rc, 8.0, fill);
        p.rect_stroke(rc, 8.0, Stroke::new(1.0, pal.btn_border), StrokeKind::Inside);
        pal.text
    };
    let text_font = FontId::proportional(12.5);
    let galley = p.layout_no_wrap(label.to_owned(), text_font, fg);
    let icon_size = 13.0;
    let gap = 6.0;
    let content_w = icon_size + gap + galley.size().x;
    let start_x = rc.center().x - content_w / 2.0;
    draw_vector_icon(p, icon, pos2(start_x + icon_size / 2.0, rc.center().y), icon_size, fg);
    p.galley(pos2(start_x + icon_size + gap, rc.center().y - galley.size().y / 2.0), galley, fg);
    enabled && resp.clicked()
}

fn paint_icon_button(
    ui: &mut Ui,
    rc: Rect,
    icon: VectorIcon,
    tooltip: &str,
    enabled: bool,
    pal: &Palette,
    id: &'static str,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rc, egui::Id::unique(id), sense);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let bg = if enabled && resp.hovered() { pal.btn_hover } else { pal.btn_bg };
    p.rect_filled(rc, 8.0, bg);
    p.rect_stroke(rc, 8.0, Stroke::new(1.0, pal.btn_border), StrokeKind::Inside);
    draw_vector_icon(p, icon, rc.center(), 14.0, if enabled { pal.text } else { pal.disabled });
    let clicked = enabled && resp.clicked();
    resp.on_hover_text(tooltip);
    clicked
}

fn paint_compact_pill(
    ui: &mut Ui,
    rc: Rect,
    icon: VectorIcon,
    label: &str,
    active: bool,
    pal: &Palette,
) -> bool {
    let resp = ui.interact(rc, egui::Id::unique("modern-footer-queue"), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let bg = if active {
        pal.accent_soft
    } else if resp.hovered() {
        pal.btn_hover
    } else {
        pal.btn_bg
    };
    let fg = if active { pal.accent } else { pal.text };
    p.rect_filled(rc, 11.0, bg);
    p.rect_stroke(rc, 11.0, Stroke::new(1.0, if active { pal.accent } else { pal.btn_border }), StrokeKind::Inside);
    draw_vector_icon(p, icon, pos2(rc.min.x + 13.0, rc.center().y), 10.5, fg);
    p.text(pos2(rc.min.x + 23.0, rc.center().y), Align2::LEFT_CENTER, label, FontId::proportional(11.0), fg);
    resp.clicked()
}

fn draw_vector_icon(p: &egui::Painter, kind: VectorIcon, c: Pos2, size: f32, color: Color32) {
    let r = size * 0.45;
    let s = Stroke::new(1.5, color);
    match kind {
        VectorIcon::All => {
            p.line_segment([c + vec2(0.0, -r), c + vec2(0.0, r * 0.7)], s);
            p.line_segment([c + vec2(-r * 0.55, r * 0.15), c + vec2(0.0, r * 0.75)], s);
            p.line_segment([c + vec2(r * 0.55, r * 0.15), c + vec2(0.0, r * 0.75)], s);
            p.line_segment([c + vec2(-r * 0.85, r), c + vec2(r * 0.85, r)], s);
        }
        VectorIcon::Active => {
            let pts = vec![
                c + vec2(r * 0.15, -r),
                c + vec2(-r * 0.65, r * 0.05),
                c + vec2(0.0, r * 0.05),
                c + vec2(-r * 0.15, r),
                c + vec2(r * 0.65, -r * 0.05),
                c + vec2(0.0, -r * 0.05),
            ];
            p.add(egui::Shape::closed_line(pts, s));
        }
        VectorIcon::Completed => {
            p.circle_stroke(c, r, s);
            p.line_segment([c + vec2(-r * 0.45, 0.0), c + vec2(-r * 0.1, r * 0.35)], s);
            p.line_segment([c + vec2(-r * 0.1, r * 0.35), c + vec2(r * 0.48, -r * 0.35)], s);
        }
        VectorIcon::Video => {
            let box_rc = Rect::from_center_size(c, vec2(r * 2.0, r * 1.45));
            p.rect_stroke(box_rc, 2.5, s, StrokeKind::Inside);
            p.add(egui::Shape::convex_polygon(
                vec![
                    c + vec2(-r * 0.25, -r * 0.35),
                    c + vec2(r * 0.42, 0.0),
                    c + vec2(-r * 0.25, r * 0.35),
                ],
                color,
                Stroke::NONE,
            ));
        }
        VectorIcon::Torrent => {
            p.circle_stroke(c, r * 0.85, s);
            p.circle_filled(c, r * 0.28, color);
        }
        VectorIcon::Archive => {
            let box_rc = Rect::from_center_size(c, vec2(r * 1.8, r * 1.65));
            p.rect_stroke(box_rc, 2.5, s, StrokeKind::Inside);
            p.line_segment([pos2(box_rc.min.x, c.y - r * 0.25), pos2(box_rc.max.x, c.y - r * 0.25)], s);
            p.line_segment([pos2(c.x - r * 0.25, c.y + r * 0.25), pos2(c.x + r * 0.25, c.y + r * 0.25)], s);
        }
        VectorIcon::Plus => {
            p.line_segment([c + vec2(-r, 0.0), c + vec2(r, 0.0)], Stroke::new(1.7, color));
            p.line_segment([c + vec2(0.0, -r), c + vec2(0.0, r)], Stroke::new(1.7, color));
        }
        VectorIcon::Play => {
            p.add(egui::Shape::convex_polygon(
                vec![c + vec2(-r * 0.5, -r * 0.7), c + vec2(r * 0.75, 0.0), c + vec2(-r * 0.5, r * 0.7)],
                color,
                Stroke::NONE,
            ));
        }
        VectorIcon::Pause => {
            let w = r * 0.38;
            let h = r * 1.3;
            p.rect_filled(Rect::from_center_size(c + vec2(-r * 0.42, 0.0), vec2(w, h)), 1.0, color);
            p.rect_filled(Rect::from_center_size(c + vec2(r * 0.42, 0.0), vec2(w, h)), 1.0, color);
        }
        VectorIcon::Trash => {
            p.line_segment([c + vec2(-r * 0.85, -r * 0.55), c + vec2(r * 0.85, -r * 0.55)], s);
            let body = Rect::from_min_max(c + vec2(-r * 0.6, -r * 0.55), c + vec2(r * 0.6, r * 0.85));
            p.rect_stroke(body, 2.0, s, StrokeKind::Inside);
            p.line_segment([c + vec2(-r * 0.25, -r * 0.85), c + vec2(r * 0.25, -r * 0.85)], s);
        }
        VectorIcon::Search => {
            let lens = c + vec2(-r * 0.2, -r * 0.2);
            p.circle_stroke(lens, r * 0.65, s);
            p.line_segment([lens + vec2(r * 0.46, r * 0.46), c + vec2(r * 0.9, r * 0.9)], s);
        }
        VectorIcon::Menu => {
            for dy in [-r * 0.6, 0.0, r * 0.6] {
                p.line_segment([c + vec2(-r * 0.85, dy), c + vec2(r * 0.85, dy)], s);
            }
        }
        VectorIcon::Clock => {
            p.circle_stroke(c, r, s);
            p.line_segment([c, c + vec2(0.0, -r * 0.55)], s);
            p.line_segment([c, c + vec2(r * 0.45, r * 0.2)], s);
        }
        VectorIcon::Settings => {
            p.circle_stroke(c, r * 0.72, s);
            p.circle_filled(c, r * 0.28, color);
        }
        VectorIcon::ChevronDown => {
            p.line_segment([c + vec2(-r * 0.65, -r * 0.25), c + vec2(0.0, r * 0.4)], s);
            p.line_segment([c + vec2(0.0, r * 0.4), c + vec2(r * 0.65, -r * 0.25)], s);
        }
        VectorIcon::Close => {
            p.line_segment([c + vec2(-r * 0.7, -r * 0.7), c + vec2(r * 0.7, r * 0.7)], s);
            p.line_segment([c + vec2(r * 0.7, -r * 0.7), c + vec2(-r * 0.7, r * 0.7)], s);
        }
        VectorIcon::Refresh => {
            p.circle_stroke(c, r * 0.75, s);
            p.line_segment([c + vec2(r * 0.45, -r * 0.75), c + vec2(r * 0.85, -r * 0.35)], s);
            p.line_segment([c + vec2(r * 0.85, -r * 0.35), c + vec2(r * 0.35, -r * 0.35)], s);
        }
    }
}
